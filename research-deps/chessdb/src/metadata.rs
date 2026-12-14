//! Portable scalar metadata vocabulary. Query composition lives in query.
pub use crate::text::TextMatch;
mod calendar;
pub use calendar::{CompiledDateRange, date_fact};
mod outcome;
pub use outcome::{AwardMethod, ScoreFacts};
mod owned;
mod scalars;
pub use owned::{AdditionalMetadata, MetadataDetails, SparseRatings};
pub use scalars::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Range {
    /// The inclusive lower bound; `None` is unbounded below.
    pub from: Option<i32>,
    /// The inclusive upper bound; `None` is unbounded above.
    pub to: Option<i32>,
}

impl Range {
    /// A range with both ends closed.
    pub fn new(from: i32, to: i32) -> Range {
        Range {
            from: Some(from),
            to: Some(to),
        }
    }

    /// A range unbounded above, which is what "at least `min`" means.
    pub fn at_least(min: i32) -> Range {
        Range {
            from: Some(min),
            to: None,
        }
    }

    /// A range unbounded below.
    pub fn at_most(max: i32) -> Range {
        Range {
            from: None,
            to: Some(max),
        }
    }

    /// Whether `value` is within the range.
    ///
    /// An inverted range — `from` above `to` — matches nothing rather than
    /// everything. Both bounds cannot be `None` in practice (that would be
    /// `Filter::All` in a slower form), and an unbounded value is tested against
    /// the bounds that exist.
    #[inline]
    pub fn contains(&self, value: i32) -> bool {
        if let Some(from) = self.from
            && value < from
        {
            return false;
        }
        if let Some(to) = self.to
            && value > to
        {
            return false;
        }
        self.from.is_some() || self.to.is_some()
    }
}

/// One portable calendar representation for logical records, header facts
/// and query bounds. Year zero is the absent-year sentinel; a known date
/// must have a valid year and consistent month/day. Query bounds require
/// known valid dates. The serialized record component layout is unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PartialDate {
    /// The year.
    #[cfg_attr(feature = "serde", serde(with = "date_year_wire"))]
    pub year: u16,
    /// The month, 1-12.
    pub month: Option<u8>,
    /// The day, 1-31.
    pub day: Option<u8>,
}

/// `year`, `month` and `day` as one integer that sorts like the date.
pub fn date_key(year: u16, month: u8, day: u8) -> i32 {
    i32::from(year) * 10_000 + i32::from(month) * 100 + i32::from(day)
}

/// Inclusive calendar range; either end may be open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    /// The earliest date.
    pub from: Option<PartialDate>,
    /// The latest date.
    pub to: Option<PartialDate>,
}

/// A base ECO code and an optional explicitly scheme-qualified subdivision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EcoCode {
    /// 0-499: A00-E99.
    pub code: u16,
    /// None means base classification only. Never compare different schemes.
    pub extension: Option<EcoExtension>,
}

/// Inclusive ECO interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EcoRange {
    /// The first code.
    pub from: EcoCode,
    /// The last code.
    pub to: EcoCode,
}

/// Known result only. An absent result is Fact::Missing, not evidence that
/// a game is ongoing. Corrupt and unsupported results remain distinct facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Score {
    WhiteWin,
    BlackWin,
    Draw,
    BothLost,
    Unfinished,
}

/// Logical tournament time-control classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TimeControl {
    /// Neither blitz, rapid nor correspondence.
    Classical,
    /// Rapid.
    Rapid,
    /// Blitz.
    Blitz,
    /// Correspondence.
    Correspondence,
}

/// How a game's main line ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ending {
    /// The side to move is checkmated.
    Mate,
    /// The side to move is stalemated.
    Stalemate,
    /// The side to move is in check and has a legal move.
    Check,
    /// None of the above.
    Other,
}

/// Semantic time-control classifications; no native flag positions are
/// implied. Multiple classifications may be known in the same source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimeControls(u8);
impl TimeControls {
    pub const fn single(class: TimeControl) -> Self {
        Self(match class {
            TimeControl::Classical => 1,
            TimeControl::Rapid => 2,
            TimeControl::Blitz => 4,
            TimeControl::Correspondence => 8,
        })
    }
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub const fn valid(self) -> bool {
        self.0 != 0 && self.0 & !15 == 0
    }
    pub const fn contains(self, class: TimeControl) -> bool {
        self.0 & Self::single(class).0 != 0
    }
}

impl PartialDate {
    /// Optional logical year, without enlarging the hot query representation.
    #[inline]
    pub fn year_opt(self) -> Option<u16> {
        (self.year != 0).then_some(self.year)
    }
    pub fn valid(self) -> bool {
        let year = self.year;
        if year == 0 || (self.month.is_none() && self.day.is_some()) {
            return false;
        }
        let Some(m) = self.month else { return true };
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days = match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return false,
        };
        self.day.is_none_or(|d| d > 0 && d <= days)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        let d = PartialDate {
            year: 2024,
            month: Some(2),
            day: Some(29),
        };
        assert!(d.valid());
        assert!(!PartialDate { year: 2023, ..d }.valid());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Fact<T> {
    Value(T),
    Missing,
    Undecodable,
    Unsupported,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TextField {
    White,
    Black,
    Event,
    Site,
    Eco,
    Round,
    Annotator,
    Source,
    WhiteLastName,
    WhiteFirstName,
    BlackLastName,
    BlackFirstName,
    AnalysisTitle,
    AnalysisAuthor,
    GuidingTextTitle,
    GuidingTextBody,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberField {
    Year,
    MainlinePlies,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Field {
    Text(TextField),
    Number(NumberField),
    Date,
    Score,
    AwardMethod,
    TimeControl,
    EcoCode,
    EventDate,
    Rating(PlayerSide, RatingKind),
    ReportedCount(CountUnit),
}

pub trait MetadataView {
    fn text(&self, field: TextField) -> Fact<&str>;
    fn number(&self, field: NumberField) -> Fact<u32>;
    fn eco_code(&self) -> Fact<EcoCode> {
        Fact::Unsupported
    }
    fn date(&self) -> Fact<PartialDate> {
        Fact::Unsupported
    }
    fn event_date(&self) -> Fact<PartialDate> {
        Fact::Unsupported
    }
    /// Exact rating kind. Non-Elo systems never enter Elo aggregates.
    fn rating(&self, _side: PlayerSide, _kind: RatingKind) -> Fact<u32> {
        Fact::Unsupported
    }
    fn reported_count(&self, _unit: CountUnit) -> Fact<ReportedCount> {
        Fact::Unsupported
    }
    fn score(&self) -> Fact<Score> {
        Fact::Unsupported
    }
    /// Optional result detail; neither a required query capability nor
    /// evidence of participation. Native drivers need not project it in
    /// score-only operations.
    fn award_method(&self) -> Fact<AwardMethod> {
        Fact::Unsupported
    }
    /// Semantic classifications, never a physical format bit mask.
    fn time_controls(&self) -> Fact<TimeControls> {
        Fact::Unsupported
    }
}

mod provenance;
pub use provenance::{BorrowedProvenance, ProvenanceSchema, ProvenanceView, SourceProvenance};

// The legacy logical Header encoded year as Option<u16>. Keep that exact
// storage representation even though queries use the compact scalar.
#[cfg(feature = "serde")]
mod date_year_wire {
    pub fn serialize<S: serde::Serializer>(year: &u16, s: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(&(*year != 0).then_some(*year), s)
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
        let year = <Option<u16> as serde::Deserialize>::deserialize(d)?;
        match year {
            Some(0) => Err(serde::de::Error::custom("zero is not a known date year")),
            other => Ok(other.unwrap_or(0)),
        }
    }
}
