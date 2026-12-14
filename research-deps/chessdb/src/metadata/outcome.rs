//! Experimental, independently usable result-detail vocabulary.
//! No change to the core record layout or mandatory query capabilities.
use super::{Fact, Score};

/// How the source explicitly classified an awarded score. This does not
/// assert that a game was played or that a complete move record exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AwardMethod {
    /// Source explicitly distinguished an ordinary result from forfeit.
    NonForfeit,
    /// Source explicitly classified the result as awarded by forfeit.
    Forfeit,
}

/// A transient projection of orthogonal result facts, not a second stored
/// score or a required execution interface. A format without the distinction
/// reports Unsupported; ambiguous individual records report Missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScoreFacts {
    pub score: Fact<Score>,
    pub award_method: Fact<AwardMethod>,
}
