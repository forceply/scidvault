//! Portable selected facts. No native bit positions, text conversion or
//! owned metadata record required for indexed access.
use super::Fact;

/// A rating system is independent of the category in which it was earned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RatingSystem {
    Elo,
    Generic,
    Iccf,
    Uscf,
    Dwz,
    Ecf,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RatingCategory {
    Unspecified,
    Classical,
    Rapid,
    Blitz,
    Correspondence,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RatingKind {
    pub system: RatingSystem,
    pub category: RatingCategory,
}
impl RatingKind {
    /// An ordinary stored Elo value, without inferred game time control.
    pub const ELO: Self = Self {
        system: RatingSystem::Elo,
        category: RatingCategory::Unspecified,
    };
    /// Enumerate the standardized rating kinds, including ordinary Elo.
    /// Order and cardinality are not native storage identifiers.
    pub fn all() -> impl Iterator<Item = Self> {
        [
            RatingSystem::Elo,
            RatingSystem::Generic,
            RatingSystem::Iccf,
            RatingSystem::Uscf,
            RatingSystem::Dwz,
            RatingSystem::Ecf,
        ]
        .into_iter()
        .flat_map(|system| {
            [
                RatingCategory::Unspecified,
                RatingCategory::Classical,
                RatingCategory::Rapid,
                RatingCategory::Blitz,
                RatingCategory::Correspondence,
            ]
            .into_iter()
            .map(move |category| Self { system, category })
        })
    }
    /// Private logical bit index, independent of native rating codes.
    pub(super) const fn bit(self) -> u32 {
        let system = match self.system {
            RatingSystem::Elo => 0,
            RatingSystem::Generic => 1,
            RatingSystem::Iccf => 2,
            RatingSystem::Uscf => 3,
            RatingSystem::Dwz => 4,
            RatingSystem::Ecf => 5,
        };
        let category = match self.category {
            RatingCategory::Unspecified => 0,
            RatingCategory::Classical => 1,
            RatingCategory::Rapid => 2,
            RatingCategory::Blitz => 3,
            RatingCategory::Correspondence => 4,
        };
        1 << (system * 5 + category)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PlayerSide {
    White,
    Black,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Rating {
    pub kind: RatingKind,
    pub value: Fact<u32>,
}

/// These are different classification schemes, not two names for the
/// same extension number. Additional provider schemes use typed extensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum EcoScheme {
    ChessBase,
    Scid,
}
impl EcoScheme {
    pub const fn max(self) -> u8 {
        match self {
            Self::ChessBase => 127,
            Self::Scid => 130,
        }
    }
    pub const fn min(self) -> u8 {
        match self {
            Self::ChessBase => 0,
            Self::Scid => 1,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EcoExtension {
    pub scheme: EcoScheme,
    pub subdivision: u8,
}
impl EcoExtension {
    pub const fn valid(self) -> bool {
        self.subdivision >= self.scheme.min() && self.subdivision <= self.scheme.max()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CountUnit {
    Plies,
    FullMoves,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CountPrecision {
    /// Source guarantees the reported value is exact in the given unit.
    Exact,
    /// No documented precision guarantee; cannot safely prune.
    Unspecified,
    /// The true value is at least the reported value.
    Saturated,
    /// The true value is congruent to the reported value modulo this number.
    Modulo(std::num::NonZeroU32),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReportedCount {
    pub value: u32,
    pub unit: CountUnit,
    pub precision: CountPrecision,
}
impl ReportedCount {
    pub fn valid(self) -> bool {
        match self.precision {
            CountPrecision::Modulo(m) => self.value < m.get(),
            _ => true,
        }
    }
    /// Evaluate bounds on the possible true count, not on its encoding.
    /// Unknown cannot select a record even under negation.
    pub fn matches(
        self,
        min: Option<u32>,
        max: Option<u32>,
    ) -> crate::query::Result<crate::query::Truth> {
        use crate::query::{QueryError, Truth};
        if !self.valid() {
            return Err(QueryError::Undecodable("reported count"));
        }
        if min.zip(max).is_some_and(|(a, b)| a > b) {
            return Err(QueryError::Invalid("count range"));
        }
        let lo = u64::from(min.unwrap_or(0));
        let hi = max.map_or(u64::MAX, u64::from);
        let v = u64::from(self.value);
        Ok(match self.precision {
            CountPrecision::Exact => Truth::known(lo <= v && v <= hi),
            CountPrecision::Unspecified => {
                if lo == 0 && hi == u64::MAX {
                    Truth::Yes
                } else {
                    Truth::Unknown
                }
            }
            CountPrecision::Saturated => {
                if v > hi {
                    Truth::No
                } else if v >= lo && hi == u64::MAX {
                    Truth::Yes
                } else {
                    Truth::Unknown
                }
            }
            CountPrecision::Modulo(m) => {
                let modulus = u64::from(m.get());
                let first = v + lo.saturating_sub(v).div_ceil(modulus) * modulus;
                if first > hi {
                    Truth::No
                } else if v >= lo && hi == u64::MAX {
                    Truth::Yes
                } else {
                    Truth::Unknown
                }
            }
        })
    }
}
