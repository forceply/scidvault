//! Experimental portable metadata view against the pinned ChessDB proposal.
//! Compiled only by qualification/metadata until the shared API is accepted.
use crate::codec::{Entry, Names};
use chessdb::{
    lifecycle::RecordState,
    metadata::{EcoCode, Fact, MetadataView, NumberField, PartialDate, Score, TextField},
};

pub(crate) struct HeaderView<'a> {
    entry: Entry,
    names: &'a Names,
    // Store only the small native ECO display projection; no formatting heap.
    eco_text: [u8; 5],
    eco_len: usize,
}

impl<'a> HeaderView<'a> {
    pub fn new(entry: Entry, names: &'a Names) -> Self {
        let mut eco_text = [0; 5];
        let mut eco_len = 0;
        if let Some((code, sub)) = eco_parts(entry.eco) {
            eco_text[0] = b'A' + (code / 100) as u8;
            eco_text[1] = b'0' + ((code / 10) % 10) as u8;
            eco_text[2] = b'0' + (code % 10) as u8;
            eco_len = 3;
            if sub > 0 {
                let n = sub - 1;
                eco_text[3] = b'a' + n / 5;
                eco_len = 4;
                if n % 5 != 0 {
                    eco_text[4] = b'0' + n % 5;
                    eco_len = 5;
                }
            }
        }
        Self {
            entry,
            names,
            eco_text,
            eco_len,
        }
    }
    fn name(&self, kind: usize, id: u32) -> Fact<&str> {
        match self.names.get(kind, id) {
            None => Fact::Undecodable,
            Some(b"" | b"?") => Fact::Missing,
            Some(raw) => std::str::from_utf8(raw).map_or(Fact::Undecodable, Fact::Value),
        }
    }
    pub fn state(&self) -> RecordState {
        if self.entry.flags & 8 == 0 {
            RecordState::Active
        } else {
            RecordState::MarkedDeleted
        }
    }
    pub fn event_date(&self) -> Fact<PartialDate> {
        date(self.entry.event_date)
    }
    pub fn reported_plies(&self) -> u16 {
        self.entry.reported_plies
    }
}

fn eco_parts(raw: u16) -> Option<(u16, u8)> {
    let x = raw.checked_sub(1)?;
    let base = x / 131;
    (base <= 499).then_some((base, (x % 131) as u8))
}

fn date(raw: u32) -> Fact<PartialDate> {
    let y = (raw >> 9) as u16;
    let m = ((raw >> 5) & 15) as u8;
    let d = (raw & 31) as u8;
    chessdb::query::date_fact(
        (y != 0).then_some(y),
        (m != 0).then_some(m),
        (d != 0).then_some(d),
    )
}
fn elo(value: u16, kind: u8) -> Fact<u32> {
    if kind > 6 || value > 4000 {
        Fact::Undecodable
    } else if kind != 0 || value == 0 {
        Fact::Missing
    } else {
        Fact::Value(u32::from(value))
    }
}

impl MetadataView for HeaderView<'_> {
    fn text(&self, field: TextField) -> Fact<&str> {
        let e = &self.entry;
        match field {
            TextField::White => self.name(0, e.white),
            TextField::Black => self.name(0, e.black),
            TextField::Event => self.name(1, e.event),
            TextField::Site => self.name(2, e.site),
            TextField::Round => self.name(3, e.round),
            TextField::Eco => {
                if e.eco == 0 {
                    Fact::Missing
                } else if self.eco_len == 0 {
                    Fact::Undecodable
                } else {
                    std::str::from_utf8(&self.eco_text[..self.eco_len])
                        .map_or(Fact::Undecodable, Fact::Value)
                }
            }
            _ => Fact::Unsupported,
        }
    }
    fn number(&self, field: NumberField) -> Fact<u32> {
        let e = &self.entry;
        match field {
            NumberField::WhiteElo => elo(e.white_elo, e.white_rating_type),
            NumberField::BlackElo => elo(e.black_elo, e.black_rating_type),
            NumberField::Year => match self.date() {
                Fact::Value(d) => Fact::Value(u32::from(d.year.expect("validated year"))),
                Fact::Missing => Fact::Missing,
                Fact::Undecodable => Fact::Undecodable,
                Fact::Unsupported => Fact::Unsupported,
            },
            _ => Fact::Unsupported,
        }
    }
    fn date(&self) -> Fact<PartialDate> {
        date(self.entry.date)
    }
    fn score(&self) -> Fact<Score> {
        match self.entry.result {
            // Provisional: no result is not evidence of a live/ongoing game.
            0 => Fact::Missing,
            1 => Fact::Value(Score::WhiteWin),
            2 => Fact::Value(Score::BlackWin),
            3 => Fact::Value(Score::Draw),
            _ => Fact::Undecodable,
        }
    }
    fn eco_code(&self) -> Fact<EcoCode> {
        match eco_parts(self.entry.eco) {
            Some((code, _)) => Fact::Value(EcoCode { code, sub: None }),
            None if self.entry.eco == 0 => Fact::Missing,
            None => Fact::Undecodable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Index;
    fn entry() -> Entry {
        let mut bytes = vec![0; 182 + 47];
        bytes[..8].copy_from_slice(b"Scid.si\0");
        bytes[8..10].copy_from_slice(&400u16.to_be_bytes());
        bytes[16] = 1;
        Index::parse(&bytes).unwrap().entry(0).unwrap()
    }
    #[test]
    fn no_rating_system_conflation() {
        assert_eq!(elo(2400, 0), Fact::Value(2400));
        for t in 1..=6 {
            assert_eq!(elo(2400, t), Fact::Missing);
        }
        assert_eq!(elo(2400, 7), Fact::Undecodable);
        assert_eq!(elo(0, 0), Fact::Missing);
    }
    #[test]
    fn complete_native_eco_text_without_shared_subcode_guess() {
        let names = Names::default();
        let mut e = entry();
        for (raw, expected) in [
            (1, "A00"),
            (2, "A00a"),
            (128, "A00z1"),
            (129, "A00z2"),
            (130, "A00z3"),
            (131, "A00z4"),
            (65500, "E99z4"),
        ] {
            e.eco = raw;
            let view = HeaderView::new(e, &names);
            assert_eq!(view.text(TextField::Eco), Fact::Value(expected));
            assert_eq!(
                view.eco_code(),
                Fact::Value(EcoCode {
                    code: (raw - 1) / 131,
                    sub: None
                })
            );
        }
    }
    #[test]
    fn partial_and_malformed_dates_remain_distinct() {
        assert_eq!(date(0), Fact::Missing);
        assert_eq!(
            date((2024 << 9) | (2 << 5) | 29),
            Fact::Value(PartialDate {
                year: Some(2024),
                month: Some(2),
                day: Some(29)
            })
        );
        assert_eq!(date((2023 << 9) | (2 << 5) | 29), Fact::Undecodable);
        assert_eq!(date(1), Fact::Undecodable);
    }
    #[test]
    fn deleted_body_and_reported_plies_are_independent() {
        let names = Names::default();
        let mut e = entry();
        e.flags = 8;
        e.reported_plies = 1023;
        let view = HeaderView::new(e, &names);
        assert_eq!(view.state(), RecordState::MarkedDeleted);
        assert_eq!(view.reported_plies(), 1023);
        assert_eq!(view.number(NumberField::MainlinePlies), Fact::Unsupported);
        assert_eq!(
            view.number(NumberField::ReportedMainlineMoves),
            Fact::Unsupported
        );
        assert_eq!(view.score(), Fact::Missing);
    }
}
