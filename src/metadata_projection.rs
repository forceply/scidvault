//! Experimental portable metadata view against the pinned ChessDB proposal.
//! Compiled only by qualification/metadata until the shared API is accepted.
use crate::codec::{IndexRecord, Names};
use chessdb::{
    lifecycle::RecordState,
    metadata::{
        CountPrecision, CountUnit, EcoCode, EcoExtension, EcoScheme, Fact, MetadataView,
        NumberField, PartialDate, PlayerSide, ProvenanceSchema, ProvenanceView, RatingCategory,
        RatingKind, RatingSystem, ReportedCount, Score, TextField,
    },
};
use std::cell::OnceCell;

pub(crate) struct HeaderView<'a> {
    entry: IndexRecord<'a>,
    names: &'a Names,
    // Only text requests initialize the inline native ECO representation.
    eco_text: OnceCell<([u8; 5], usize)>,
}

impl<'a> HeaderView<'a> {
    #[inline]
    pub fn new(entry: IndexRecord<'a>, names: &'a Names) -> Self {
        Self {
            entry,
            names,
            eco_text: OnceCell::new(),
        }
    }
    fn eco_text(&self) -> Fact<&str> {
        let raw = self.entry.eco();
        if raw == 0 {
            return Fact::Missing;
        }
        let Some((code, sub)) = eco_parts(raw) else {
            return Fact::Undecodable;
        };
        let (text, len) = self.eco_text.get_or_init(|| {
            let mut t = [0; 5];
            t[0] = b'A' + (code / 100) as u8;
            t[1] = b'0' + ((code / 10) % 10) as u8;
            t[2] = b'0' + (code % 10) as u8;
            let mut len = 3;
            if sub > 0 {
                let n = sub - 1;
                t[3] = b'a' + n / 5;
                len = 4;
                if n % 5 != 0 {
                    t[4] = b'0' + n % 5;
                    len = 5;
                }
            }
            (t, len)
        });
        std::str::from_utf8(&text[..*len]).map_or(Fact::Undecodable, Fact::Value)
    }
    fn name(&self, kind: usize, id: u32) -> Fact<&str> {
        match self.names.get(kind, id) {
            None => Fact::Undecodable,
            Some(b"" | b"?") => Fact::Missing,
            Some(raw) => std::str::from_utf8(raw).map_or(Fact::Undecodable, Fact::Value),
        }
    }
    pub fn state(&self) -> RecordState {
        if self.entry.flags() & 8 == 0 {
            RecordState::Active
        } else {
            RecordState::MarkedDeleted
        }
    }
    pub fn provenance(
        &self,
        origin: chessdb::query::Snapshot,
        id: chessdb::GameId,
    ) -> ProvenanceView<'a> {
        static SCHEMA: ProvenanceSchema =
            ProvenanceSchema::new("io.github.forceply.scidvault", "native-index", 1);
        ProvenanceView::from_static(&SCHEMA, Some(origin), Some(id), self.entry.bytes())
            .expect("bounded native index")
    }
    pub fn reported_plies(&self) -> u16 {
        self.entry.reported_plies()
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
        match field {
            TextField::White => self.name(0, self.entry.name_ids()[0]),
            TextField::Black => self.name(0, self.entry.name_ids()[1]),
            TextField::Event => self.name(1, self.entry.name_ids()[2]),
            TextField::Site => self.name(2, self.entry.name_ids()[3]),
            TextField::Round => self.name(3, self.entry.name_ids()[4]),
            TextField::Eco => self.eco_text(),
            _ => Fact::Unsupported,
        }
    }
    fn number(&self, field: NumberField) -> Fact<u32> {
        match field {
            NumberField::WhiteElo => {
                let w = self.entry.rating_words().0;
                elo(w & 0xfff, (w >> 12) as u8)
            }
            NumberField::BlackElo => {
                let w = self.entry.rating_words().1;
                elo(w & 0xfff, (w >> 12) as u8)
            }
            NumberField::Year => match self.date() {
                Fact::Value(d) => Fact::Value(u32::from(d.year)),
                Fact::Missing => Fact::Missing,
                Fact::Undecodable => Fact::Undecodable,
                Fact::Unsupported => Fact::Unsupported,
            },
            _ => Fact::Unsupported,
        }
    }
    fn date(&self) -> Fact<PartialDate> {
        date(self.entry.dates().0)
    }
    fn event_date(&self) -> Fact<PartialDate> {
        date(self.entry.dates().1)
    }
    fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        let (w, b) = self.entry.rating_words();
        let raw = match side {
            PlayerSide::White => w,
            PlayerSide::Black => b,
        };
        let value = raw & 0xfff;
        let system = match raw >> 12 {
            0 => RatingSystem::Elo,
            1 | 2 => RatingSystem::Generic,
            3 => RatingSystem::Iccf,
            4 => RatingSystem::Uscf,
            5 => RatingSystem::Dwz,
            6 => RatingSystem::Ecf,
            _ => return Fact::Undecodable,
        };
        if value > 4000 {
            return Fact::Undecodable;
        }
        let category = if raw >> 12 == 2 {
            RatingCategory::Rapid
        } else {
            RatingCategory::Unspecified
        };
        if value == 0 || kind != (RatingKind { system, category }) {
            Fact::Missing
        } else {
            Fact::Value(u32::from(value))
        }
    }
    fn reported_count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        if unit == CountUnit::Plies {
            Fact::Value(ReportedCount {
                value: u32::from(self.entry.reported_plies()),
                unit,
                precision: CountPrecision::Modulo(std::num::NonZeroU32::new(1024).unwrap()),
            })
        } else {
            Fact::Unsupported
        }
    }
    fn score(&self) -> Fact<Score> {
        match self.entry.score() {
            // Provisional: no result is not evidence of a live/ongoing game.
            0 => Fact::Missing,
            1 => Fact::Value(Score::WhiteWin),
            2 => Fact::Value(Score::BlackWin),
            3 => Fact::Value(Score::Draw),
            _ => Fact::Undecodable,
        }
    }
    fn eco_code(&self) -> Fact<EcoCode> {
        match eco_parts(self.entry.eco()) {
            Some((code, sub)) => Fact::Value(EcoCode {
                code,
                extension: (sub != 0).then_some(EcoExtension {
                    scheme: EcoScheme::Scid,
                    subdivision: sub,
                }),
            }),
            None if self.entry.eco() == 0 => Fact::Missing,
            None => Fact::Undecodable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Index;
    fn index_bytes() -> Vec<u8> {
        let mut bytes = vec![0; 182 + 47];
        bytes[..8].copy_from_slice(b"Scid.si\0");
        bytes[8..10].copy_from_slice(&400u16.to_be_bytes());
        bytes[16] = 1;
        bytes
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
        let mut bytes = index_bytes();
        for (raw, expected) in [
            (1, "A00"),
            (2, "A00a"),
            (128, "A00z1"),
            (129, "A00z2"),
            (130, "A00z3"),
            (131, "A00z4"),
            (65500, "E99z4"),
        ] {
            bytes[182 + 23..182 + 25].copy_from_slice(&u16::to_be_bytes(raw));
            let index = Index::parse(&bytes).unwrap();
            let view = HeaderView::new(index.view(0).unwrap(), &names);
            assert_eq!(view.text(TextField::Eco), Fact::Value(expected));
            assert_eq!(
                view.eco_code(),
                Fact::Value(EcoCode {
                    code: (raw - 1) / 131,
                    extension: ((raw - 1) % 131 != 0).then_some(EcoExtension {
                        scheme: EcoScheme::Scid,
                        subdivision: ((raw - 1) % 131) as u8
                    })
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
                year: 2024,
                month: Some(2),
                day: Some(29)
            })
        );
        assert_eq!(date((2023 << 9) | (2 << 5) | 29), Fact::Undecodable);
        assert_eq!(date(1), Fact::Undecodable);
    }
    #[test]
    fn typed_native_rating_and_wrapped_count() {
        let names = Names::default();
        let mut bytes = index_bytes();
        for (code, system, category) in [
            (0, RatingSystem::Elo, RatingCategory::Unspecified),
            (1, RatingSystem::Generic, RatingCategory::Unspecified),
            (2, RatingSystem::Generic, RatingCategory::Rapid),
            (3, RatingSystem::Iccf, RatingCategory::Unspecified),
            (4, RatingSystem::Uscf, RatingCategory::Unspecified),
            (5, RatingSystem::Dwz, RatingCategory::Unspecified),
            (6, RatingSystem::Ecf, RatingCategory::Unspecified),
        ] {
            bytes[182 + 29..182 + 31].copy_from_slice(&((code << 12) | 2400u16).to_be_bytes());
            let index = Index::parse(&bytes).unwrap();
            let raw = index.view(0).unwrap();
            let view = HeaderView::new(raw, &names);
            assert_eq!(
                view.rating(PlayerSide::White, RatingKind { system, category }),
                Fact::Value(2400)
            );
            let p = view.provenance(
                chessdb::query::Snapshot {
                    source: [5; 16],
                    generation: 0,
                },
                chessdb::GameId(0),
            );
            assert_eq!(p.bytes.as_ptr(), raw.bytes().as_ptr());
            assert_eq!(p.bytes.len(), 47);
        }
    }
    #[test]
    fn deleted_body_and_reported_plies_are_independent() {
        let names = Names::default();
        let mut bytes = index_bytes();
        bytes[182 + 8] = 8;
        bytes[182 + 37] = 255;
        bytes[182 + 38] = 192;
        let index = Index::parse(&bytes).unwrap();
        let view = HeaderView::new(index.view(0).unwrap(), &names);
        assert_eq!(view.state(), RecordState::MarkedDeleted);
        assert_eq!(view.reported_plies(), 1023);
        assert!(matches!(
            view.reported_count(CountUnit::Plies),
            Fact::Value(ReportedCount {
                value: 1023,
                precision: CountPrecision::Modulo(_),
                ..
            })
        ));
        assert_eq!(view.number(NumberField::MainlinePlies), Fact::Unsupported);
        assert_eq!(
            view.number(NumberField::ReportedMainlineMoves),
            Fact::Unsupported
        );
        assert_eq!(view.score(), Fact::Missing);
    }
}
