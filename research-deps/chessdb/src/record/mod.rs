//! Canonical owned logical records, independent of database storage and native source format.
use gigachess::{BOARD96_SIZE, Board};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
pub mod projection;
pub mod records;
pub type MoveWord = u16;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    Invalid(String),
    Corrupt(String),
    Unsupported(&'static str),
    ReadOnly,
    Conflict,
    /// Retryable resource admission refusal; no transaction was started.
    Busy,
    Cancelled,
    NotFound,
    StaleCursor,
    CursorQueryMismatch,
    ResourceLimit,
    Unavailable(String),
    Internal(String),
    Io(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
impl From<crate::query::QueryError> for Error {
    fn from(e: crate::query::QueryError) -> Self {
        use crate::query::QueryError as Q;
        match e {
            Q::Invalid(s) => Self::Invalid(s.into()),
            Q::Unsupported(s) => Self::Unsupported(s),
            Q::Undecodable(s) => Self::Corrupt(s.into()),
            Q::Cancelled => Self::Cancelled,
            Q::StaleCursor => Self::StaleCursor,
            Q::CursorQueryMismatch => Self::CursorQueryMismatch,
            Q::SnapshotConflict => Self::Conflict,
            Q::ResourceLimit => Self::ResourceLimit,
            Q::Backend(s) => Self::Internal(s.into()),
        }
    }
}

pub use crate::{GameId, query::Snapshot};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EntityId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Start {
    Standard,
    Fen { fen: String, chess960: bool },
    Board96(Vec<u8>),
}
impl Start {
    pub fn board(&self) -> Result<Board> {
        match self {
            Self::Standard => Ok(Board::startpos()),
            Self::Fen { fen, chess960 } => fen_with_variant(fen, *chess960),
            Self::Board96(bytes) => {
                if bytes.len() != BOARD96_SIZE {
                    return Err(Error::Invalid("Board96 length".into()));
                }
                Board::from_board96(bytes).map_err(|e| Error::Invalid(format!("{e:?}")))
            }
        }
    }
}
pub use crate::metadata::{Fact, PartialDate, Score};
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Entity {
    pub id: Option<EntityId>,
    pub name: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Header {
    pub id: GameId,
    pub white: Entity,
    pub black: Entity,
    pub event: Entity,
    pub site: Entity,
    pub date: PartialDate,
    pub white_elo: Fact<u32>,
    pub black_elo: Fact<u32>,
    pub result: Fact<Score>,
    pub eco: Option<String>,
    pub round: Option<String>,
    pub tags: BTreeMap<String, String>,
    pub mainline_plies: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Annotation {
    pub before: Vec<String>,
    pub after: Vec<String>,
    pub nags: Vec<u16>,
}
/// Variations at a node replace that node's move, starting from its preceding position.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Node {
    pub word: MoveWord,
    pub annotation: Annotation,
    pub alternatives: Vec<Line>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Line {
    pub initial_comments: Vec<String>,
    pub moves: Vec<Node>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Game {
    pub header: Header,
    pub start: Start,
    pub line: Line,
}

#[derive(Clone, Default)]
pub struct Cancel(
    Arc<AtomicBool>,
    Option<std::time::Instant>,
    Option<Arc<[Cancel; 2]>>,
);
impl Cancel {
    pub fn with_deadline(deadline: std::time::Instant) -> Self {
        Self(Arc::new(AtomicBool::new(false)), Some(deadline), None)
    }
    /// A scoped operation observes both caller and resource-policy cancellation.
    pub fn linked(&self, other: &Self) -> Self {
        Self(
            Arc::new(AtomicBool::new(false)),
            None,
            Some(Arc::new([self.clone(), other.clone()])),
        )
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }
    pub fn check(&self) -> Result<()> {
        if self.0.load(Ordering::Acquire)
            || self
                .1
                .is_some_and(|deadline| std::time::Instant::now() >= deadline)
            || self
                .2
                .as_ref()
                .is_some_and(|parents| parents.iter().any(|c| c.check().is_err()))
        {
            Err(Error::Cancelled)
        } else {
            Ok(())
        }
    }
}
/// FEN cannot always express the variant (e.g. no castling rights). The
/// explicit Chess960 flag is authoritative in that case.
pub fn fen_with_variant(fen: &str, chess960: bool) -> Result<Board> {
    gigachess::fen::parse_fen_with_variant(
        fen,
        if chess960 {
            gigachess::Variant::Chess960
        } else {
            gigachess::Variant::Standard
        },
    )
    .map_err(|e| Error::Invalid(e.to_string()))
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use super::*;
    #[test]
    fn logical_record_serialization_preserves_original_field_order() {
        let game = Game {
            header: Header {
                id: GameId(1),
                white: Entity::default(),
                black: Entity::default(),
                event: Entity::default(),
                site: Entity::default(),
                date: PartialDate::default(),
                white_elo: Fact::Missing,
                black_elo: Fact::Missing,
                result: Fact::Missing,
                eco: None,
                round: None,
                tags: BTreeMap::new(),
                mainline_plies: 0,
            },
            start: Start::Standard,
            line: Line::default(),
        };
        let record = records::PlayableRecord {
            attributes: records::RecordAttributes::authored(&game).unwrap(),
            game,
        };
        let bytes = bincode::serialize(&record).unwrap();
        assert_eq!(
            bytes,
            bincode::serialize(&(&record.game, &record.attributes)).unwrap()
        );
        assert_eq!(
            bincode::deserialize::<records::PlayableRecord>(&bytes).unwrap(),
            record
        );
        assert_eq!(
            serde_json::to_value(&record).unwrap()["game"]["header"]["id"],
            1
        );
        projection::validate_game(&record.game, &Cancel::default()).unwrap();
    }
}
