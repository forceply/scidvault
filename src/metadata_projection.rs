//! Native borrowed metadata projection. ChessDB owns portable facts and
//! semantic evaluation; pin the coordinated candidate until publication.
use crate::codec::{IndexRecord, Names};
use chessdb::{
    lifecycle::RecordState,
    metadata::{
        BorrowedProvenance, CountPrecision, CountUnit, EcoCode, EcoExtension, EcoScheme, Fact,
        MetadataView, NumberField, PartialDate, PlayerSide, ProvenanceSchema, ProvenanceView,
        RatingCategory, RatingKind, RatingSystem, ReportedCount, Score, TextField,
    },
};
use std::cell::OnceCell;

/// One metadata projection for both physical layouts, statically specialized
/// by row/name access. Legacy header scans retain their borrowed representation.
pub(crate) trait RowFacts: Copy {
    fn name_ids(self) -> [u32; 5];
    fn flags(self) -> u32;
    fn dates(self) -> (u32, u32);
    fn game_date(self) -> u32;
    fn rating_words(self) -> (u16, u16);
    fn score(self) -> u8;
    fn eco(self) -> u16;
    fn reported_plies(self) -> u16;
    fn raw(&self) -> &[u8];
}
impl RowFacts for IndexRecord<'_> {
    fn name_ids(self) -> [u32; 5] {
        self.name_ids()
    }
    fn flags(self) -> u32 {
        self.flags()
    }
    fn dates(self) -> (u32, u32) {
        self.dates()
    }
    fn game_date(self) -> u32 {
        self.game_date()
    }
    fn rating_words(self) -> (u16, u16) {
        self.rating_words()
    }
    fn score(self) -> u8 {
        self.score()
    }
    fn eco(self) -> u16 {
        self.eco()
    }
    fn reported_plies(self) -> u16 {
        self.reported_plies()
    }
    fn raw(&self) -> &[u8] {
        self.bytes()
    }
}
impl RowFacts for crate::codec::si5::RowView<'_> {
    fn name_ids(self) -> [u32; 5] {
        self.ids()
    }
    fn flags(self) -> u32 {
        self.flags()
    }
    fn dates(self) -> (u32, u32) {
        let [game, event] = self.dates();
        (game, event)
    }
    fn game_date(self) -> u32 {
        self.dates()[0]
    }
    fn rating_words(self) -> (u16, u16) {
        let [w, b] = self.ratings();
        let [wt, bt] = self.rating_types();
        (w | u16::from(wt) << 12, b | u16::from(bt) << 12)
    }
    fn score(self) -> u8 {
        self.score()
    }
    fn eco(self) -> u16 {
        self.eco()
    }
    fn reported_plies(self) -> u16 {
        self.reported_plies()
    }
    fn raw(&self) -> &[u8] {
        self.bytes()
    }
}
pub(crate) trait NameFacts {
    fn name(&self, slot: usize, kind: usize, id: u32) -> Fact<&str>;
}
impl NameFacts for &Names {
    fn name(&self, _slot: usize, kind: usize, id: u32) -> Fact<&str> {
        match self.get(kind, id) {
            None => Fact::Undecodable,
            Some(b"" | b"?") => Fact::Missing,
            Some(raw) => self
                .decode_name(kind, id, raw)
                .map_or(Fact::Undecodable, Fact::Value),
        }
    }
}
/// Only legacy text explicitly requested for a SI5 header needs decoding;
/// native UTF-8 stays borrowed. No cache allocation on the legacy hot path.
enum NameSource5<'a> {
    Raw([Option<&'a [u8]>; 5]),
    Directory(&'a crate::codec::si5::Names<'a>),
}
pub(crate) struct Names5<'a> {
    source: NameSource5<'a>,
    encoding: crate::codec::TextEncoding,
    decoded: [OnceCell<Option<String>>; 5],
}
impl NameFacts for Names5<'_> {
    fn name(&self, slot: usize, kind: usize, id: u32) -> Fact<&str> {
        let Some(raw) = (match &self.source {
            NameSource5::Raw(raw) => raw[slot],
            NameSource5::Directory(names) => names.get(kind, id),
        }) else {
            return Fact::Undecodable;
        };
        if raw == b"" || raw == b"?" {
            return Fact::Missing;
        }
        if self.encoding == crate::codec::TextEncoding::Utf8 || raw.is_ascii() {
            return std::str::from_utf8(raw).map_or(Fact::Undecodable, Fact::Value);
        }
        self.decoded[slot]
            .get_or_init(|| self.encoding.decode(raw).map(|x| x.into_owned()))
            .as_deref()
            .map_or(Fact::Undecodable, Fact::Value)
    }
}

pub(crate) struct NativeHeaderView<R, N> {
    entry: R,
    names: N,
    eco_text: OnceCell<([u8; 5], usize)>,
}
pub(crate) type HeaderView<'a> = NativeHeaderView<IndexRecord<'a>, &'a Names>;
pub(crate) type HeaderView5<'a> = NativeHeaderView<crate::codec::si5::RowView<'a>, Names5<'a>>;

impl<'a> HeaderView<'a> {
    #[inline]
    pub fn new(entry: IndexRecord<'a>, names: &'a Names) -> Self {
        Self {
            entry,
            names,
            eco_text: OnceCell::new(),
        }
    }
}
impl<'a> HeaderView5<'a> {
    pub fn new5(
        entry: crate::codec::si5::RowView<'a>,
        raw: [Option<&'a [u8]>; 5],
        encoding: crate::codec::TextEncoding,
    ) -> Self {
        Self {
            entry,
            names: Names5 {
                source: NameSource5::Raw(raw),
                encoding,
                decoded: Default::default(),
            },
            eco_text: OnceCell::new(),
        }
    }
    /// Resolve only the requested dictionary slot. Board-only and scalar
    /// operations do not touch the namebase; missing/invalid IDs retain
    /// the same typed facts when a consumer actually asks for them.
    pub fn indexed5(
        entry: crate::codec::si5::RowView<'a>,
        directory: &'a crate::codec::si5::Names<'a>,
        encoding: crate::codec::TextEncoding,
    ) -> Self {
        Self {
            entry,
            names: Names5 {
                source: NameSource5::Directory(directory),
                encoding,
                decoded: Default::default(),
            },
            eco_text: OnceCell::new(),
        }
    }
}
impl<R: RowFacts, N: NameFacts> NativeHeaderView<R, N> {
    pub fn row(&self) -> R {
        self.entry
    }
    pub fn schema(&self) -> &'static ProvenanceSchema {
        match self.entry.raw().len() {
            56 => &SI5,
            47 => &SI4,
            _ => &SI3,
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
    pub fn state(&self) -> RecordState {
        if self.entry.flags() & 8 == 0 {
            RecordState::Active
        } else {
            RecordState::MarkedDeleted
        }
    }
    pub fn event_date(&self) -> Fact<PartialDate> {
        date(self.entry.dates().1)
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
#[inline]
pub(crate) fn elo(word: u16) -> Fact<u32> {
    // Physical rating code 0 is Elo; codes 1..6 are other known
    // systems. Retain exact malformed-value and unknown-code semantics.
    let value = word & 0xfff;
    if value > 4000 || word >> 12 > 6 {
        Fact::Undecodable
    } else if word >> 12 == 0 && value != 0 {
        Fact::Value(u32::from(value))
    } else {
        Fact::Missing
    }
}
pub(crate) fn rating_kind(kind: u8) -> Option<RatingKind> {
    use RatingCategory::{Rapid, Unspecified};
    use RatingSystem::*;
    let (system, category) = match kind {
        0 => (Elo, Unspecified),
        1 => (Generic, Unspecified),
        2 => (Generic, Rapid),
        3 => (Iccf, Unspecified),
        4 => (Uscf, Unspecified),
        5 => (Dwz, Unspecified),
        6 => (Ecf, Unspecified),
        _ => return None,
    };
    Some(RatingKind { system, category })
}
// Native rating coverage is a property of the format, not the row.
// Keep the mapping independent of ChessDB's eventual owned representation.
#[inline]
pub(crate) fn supports_rating(kind: RatingKind) -> bool {
    use RatingCategory::{Rapid, Unspecified};
    use RatingSystem::*;
    matches!(
        (kind.system, kind.category),
        (Elo | Generic | Iccf | Uscf | Dwz | Ecf, Unspecified) | (Generic, Rapid)
    )
}
fn rating(word: u16, kind: RatingKind) -> Fact<u32> {
    if !supports_rating(kind) {
        return Fact::Unsupported;
    }
    let value = word & 0xfff;
    match rating_kind((word >> 12) as u8) {
        None => Fact::Undecodable,
        Some(_) if value > 4000 => Fact::Undecodable,
        Some(k) if k == kind && value != 0 => Fact::Value(u32::from(value)),
        _ => Fact::Missing,
    }
}
static SI3: ProvenanceSchema = ProvenanceSchema::new("forceply.scidvault", "si3-index", 1);
static SI4: ProvenanceSchema = ProvenanceSchema::new("forceply.scidvault", "si4-index", 1);
static SI5: ProvenanceSchema = ProvenanceSchema::new("forceply.scidvault", "si5-index", 1);
impl<R: RowFacts, N: NameFacts> BorrowedProvenance for NativeHeaderView<R, N> {
    type Error = chessdb::record::Error;
    fn visit_provenance<V>(
        &self,
        mut visit: impl FnMut(ProvenanceView<'_>) -> Result<(), V>,
    ) -> Result<(), chessdb::read::VisitError<Self::Error, V>> {
        // This borrowed view has no snapshot or source-local identity
        // attached yet. Session-level integration must supply both.
        visit(
            ProvenanceView::from_static(self.schema(), None, None, self.entry.raw())
                .map_err(chessdb::read::VisitError::Driver)?,
        )
        .map_err(chessdb::read::VisitError::Visitor)
    }
}
impl<R: RowFacts, N: NameFacts> MetadataView for NativeHeaderView<R, N> {
    fn text(&self, field: TextField) -> Fact<&str> {
        match field {
            TextField::White => self.names.name(0, 0, self.entry.name_ids()[0]),
            TextField::Black => self.names.name(1, 0, self.entry.name_ids()[1]),
            TextField::Event => self.names.name(2, 1, self.entry.name_ids()[2]),
            TextField::Site => self.names.name(3, 2, self.entry.name_ids()[3]),
            TextField::Round => self.names.name(4, 3, self.entry.name_ids()[4]),
            TextField::Eco => self.eco_text(),
            _ => Fact::Unsupported,
        }
    }
    fn number(&self, field: NumberField) -> Fact<u32> {
        match field {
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
        date(self.entry.game_date())
    }
    fn event_date(&self) -> Fact<PartialDate> {
        date(self.entry.dates().1)
    }
    fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
        let (w, b) = self.entry.rating_words();
        let word = match side {
            PlayerSide::White => w,
            PlayerSide::Black => b,
        };
        if kind == RatingKind::ELO {
            elo(word)
        } else {
            rating(word, kind)
        }
    }
    fn reported_count(&self, unit: CountUnit) -> Fact<ReportedCount> {
        match unit {
            CountUnit::Plies => Fact::Value(ReportedCount {
                value: u32::from(self.entry.reported_plies()),
                unit,
                precision: CountPrecision::Modulo(std::num::NonZeroU32::new(1024).unwrap()),
            }),
            CountUnit::FullMoves => Fact::Unsupported,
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
    fn si5_typed_fields_and_explicit_text() {
        use crate::codec::{TextEncoding, si5};
        let row = si5::Row {
            dates: [(2024 << 9) | (2 << 5) | 29, (1900 << 9) | (12 << 5) | 31],
            ratings: [2400, 2300],
            rating_types: [0, 4],
            flags: 8,
            plies: 1023,
            result: 3,
            eco: 120 * 131 + 130 + 1,
            ..Default::default()
        };
        let bytes = row.encode().unwrap();
        let index = si5::Index::parse(&bytes).unwrap();
        let raw = [
            Some(b"Caf\xe9".as_slice()),
            Some(b"Beta".as_slice()),
            Some(b"?".as_slice()),
            None,
            Some(b"1".as_slice()),
        ];
        let view = HeaderView5::new5(index.view(0).unwrap(), raw, TextEncoding::Utf8);
        assert_eq!(view.text(TextField::White), Fact::Undecodable);
        assert_eq!(view.text(TextField::Event), Fact::Missing);
        assert_eq!(view.text(TextField::Site), Fact::Undecodable);
        assert_eq!(view.text(TextField::Eco), Fact::Value("B20z4"));
        assert_eq!(view.date(), date(row.dates[0]));
        assert_eq!(view.event_date(), date(row.dates[1]));
        assert_eq!(
            view.rating(PlayerSide::White, RatingKind::ELO),
            Fact::Value(2400)
        );
        assert_eq!(
            view.rating(PlayerSide::Black, RatingKind::ELO),
            Fact::Missing
        );
        assert_eq!(
            view.rating(PlayerSide::Black, rating_kind(4).unwrap()),
            Fact::Value(2300)
        );
        assert_eq!(view.score(), Fact::Value(Score::Draw));
        assert_eq!(view.state(), RecordState::MarkedDeleted);
        assert_eq!(view.reported_plies(), 1023);
        let explicit = HeaderView5::new5(index.view(0).unwrap(), raw, TextEncoding::Latin1);
        assert_eq!(explicit.text(TextField::White), Fact::Value("Café"));
    }
    #[test]
    fn no_rating_system_conflation() {
        assert_eq!(elo(2400), Fact::Value(2400));
        for t in 1u8..=6 {
            assert_eq!(elo(2400 | (u16::from(t) << 12)), Fact::Missing);
        }
        assert_eq!(elo(2400 | (7 << 12)), Fact::Undecodable);
        assert_eq!(elo(0), Fact::Missing);
    }
    #[test]
    fn supported_rating_domain_is_not_inferred_from_row_values() {
        use RatingCategory::*;
        use RatingSystem::*;
        for system in [Elo, Generic, Iccf, Uscf, Dwz, Ecf] {
            for category in [Unspecified, Classical, Rapid, Blitz, Correspondence] {
                let kind = RatingKind { system, category };
                let native = (0..=6).find(|&code| rating_kind(code) == Some(kind));
                assert_eq!(supports_rating(kind), native.is_some());
                for code in 0..=15u16 {
                    for value in [0, 1, 2400, 4000, 4001, 4095] {
                        let expected = match native {
                            None => Fact::Unsupported,
                            Some(_) if code > 6 || value > 4000 => Fact::Undecodable,
                            Some(k) if u16::from(k) == code && value != 0 => {
                                Fact::Value(u32::from(value))
                            }
                            Some(_) => Fact::Missing,
                        };
                        assert_eq!(rating(code << 12 | value, kind), expected);
                    }
                }
            }
        }
    }
    #[test]
    fn complete_native_eco_text_and_scheme() {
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
                    extension: (((raw - 1) % 131) != 0).then_some(EcoExtension {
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
        assert_eq!(view.number(NumberField::MainlinePlies), Fact::Unsupported);
        assert_eq!(view.reported_count(CountUnit::FullMoves), Fact::Unsupported);
        assert_eq!(view.score(), Fact::Missing);
    }
}

#[cfg(test)]
mod optimized_elo_tests {
    use super::*;
    #[test]
    fn every_packed_rating_word_matches_typed_projection() {
        for word in 0..=u16::MAX {
            assert_eq!(elo(word), rating(word, RatingKind::ELO), "{word:04x}");
        }
    }
}
