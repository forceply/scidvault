//! Storage-independent chess database query contracts and native execution primitives.
//!
//! ChessDB defines shared semantics for database readers, writers and consumers.
//! It does not open database files or implement chess rules: use a native backend
//! such as CBVault or PlyByte, and GigaChess for board and move operations.
//! Backend capabilities and annotation inventory must be checked explicitly.
//! The 0.x API is experimental. See the repository documentation and examples.
#![forbid(unsafe_code)]
use gigachess::{Color, Role};
/// What may stand on a square of a fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Man {
    /// A piece of a colour.
    Piece(Color, Role),
    /// Any man of a colour: the dialog's white or black joker.
    Any(Color),
}

impl Man {
    /// The man with its colour swapped.
    pub fn swapped(self) -> Man {
        match self {
            Man::Piece(c, r) => Man::Piece(c.other(), r),
            Man::Any(c) => Man::Any(c.other()),
        }
    }
}

/// One board of the page: men on squares (0 = a1 … 63 = h8).
///
/// On the "Or" and "Exclude" boards a square may hold several men.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fragment {
    /// The men and their squares.
    pub men: Vec<(u8, Man)>,
}

impl Fragment {
    /// Whether nothing is set on this board.
    pub fn is_empty(&self) -> bool {
        self.men.is_empty()
    }
}

/// How move numbers are assigned to positions during a position search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MoveNumbering {
    /// Use each position's game/FEN fullmove number: starts at the initial
    /// board's fullmove number and advances after each Black move.
    #[default]
    Fen,
    /// Number moves relative to the start of the record: the initial board and
    /// first move are labelled move 1 regardless of a custom FEN fullmove
    /// number, advancing after each Black move (preserving turn semantics).
    Relative,
}

/// Reusable query primitives, not a storage/query planner.
pub mod matcher;

/// Canonical source-local game identity. Interpret together with a snapshot.
/// Internal format slots remain private.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GameId(pub u64);
impl From<u32> for GameId {
    fn from(v: u32) -> Self {
        Self(u64::from(v))
    }
}
impl TryFrom<GameId> for u32 {
    type Error = std::num::TryFromIntError;
    fn try_from(v: GameId) -> Result<Self, Self::Error> {
        u32::try_from(v.0)
    }
}

pub mod metadata;
pub mod text;

/// A branch-path pair is (zero-based replacement ply in its parent line,
/// zero-based sibling ordinal). Ply is absolute from the record start.
/// A next move is the canonical moves2 word; None denotes a terminal board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OccurrenceRef<'a> {
    pub game: GameId,
    pub variation: &'a [u32],
    pub ply: u32,
    pub next: Option<u16>,
}
impl OccurrenceRef<'_> {
    pub fn well_formed(&self) -> bool {
        self.variation.len().is_multiple_of(2)
            && self
                .variation
                .chunks_exact(2)
                .map(|p| u64::from(p[0]))
                .sum::<u64>()
                <= u64::from(self.ply)
    }
}
/// Independent borrowed header profile, scoped to the native session.
pub trait BorrowedHeader: read::Session {
    type Header<'a>: metadata::MetadataView
    where
        Self: 'a;
    fn borrowed_header(&self, id: GameId) -> Result<Self::Header<'_>, Self::Error>;
}

/// Native mainline view. Implementations may borrow mapped bytes or scratch.
pub trait MainlineView {
    fn start(&self) -> record::Result<gigachess::Board>;
    fn moves(&self) -> VariationLine<'_>;
}

/// Independent borrowed mainline profile. No header materialization required.
pub trait BorrowedMainline: read::Session {
    type Scratch: Default;
    type Mainline<'a>: MainlineView
    where
        Self: 'a;
    fn borrowed_mainline<'a>(
        &'a self,
        id: GameId,
        scratch: &'a mut Self::Scratch,
    ) -> Result<Self::Mainline<'a>, Self::Error>;
}

pub mod parse;

pub mod annotation;
pub mod events;
pub mod material;
pub mod query;

/// A line of canonical moves2 words, borrowed either from native mapped
/// little-endian bytes or reusable decoded words. The callback lifetime
/// is deliberately transient on both backends.
#[derive(Clone, Copy, Debug)]
pub struct VariationLine<'a>(LineWords<'a>);
#[derive(Clone, Copy, Debug)]
enum LineWords<'a> {
    LittleEndian(&'a [u8]),
    Native(&'a [u16]),
}
impl<'a> VariationLine<'a> {
    pub fn from_le_bytes(words: &'a [u8]) -> query::Result<Self> {
        if !words.len().is_multiple_of(2) {
            return Err(query::QueryError::Invalid("odd moves2 line"));
        }
        Ok(Self(LineWords::LittleEndian(words)))
    }
    pub fn from_words(words: &'a [u16]) -> Self {
        Self(LineWords::Native(words))
    }
    pub fn len(self) -> usize {
        match self.0 {
            LineWords::LittleEndian(b) => b.len() / 2,
            LineWords::Native(w) => w.len(),
        }
    }
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
    pub fn moves(self) -> impl ExactSizeIterator<Item = u16> + DoubleEndedIterator + 'a {
        (0..self.len()).map(move |i| match self.0 {
            LineWords::LittleEndian(b) => u16::from_le_bytes([b[i * 2], b[i * 2 + 1]]),
            LineWords::Native(w) => w[i],
        })
    }
}
/// Backend-native variation access. Each callback receives a transient
/// branch path and line view, never an owned annotated game. Native
/// delivery order may differ; path identity is canonical, ordering is not
/// promised. A visitor error stops delivery; an error from the underlying
/// stream can follow an already delivered prefix. Visitor failures retain\n/// their original type and are never classified as a native driver failure.
pub trait BorrowedVariations: read::Session {
    type Scratch: Default;
    fn visit_variations<V>(
        &self,
        id: GameId,
        scratch: &mut Self::Scratch,
        visit: impl FnMut(&[u32], VariationLine<'_>) -> Result<(), V>,
    ) -> Result<(), read::VisitError<Self::Error, V>>;
}
#[cfg(test)]
mod variation_view_tests {
    use super::*;
    #[test]
    fn borrowed_native_and_mapped_words_are_identical() {
        let words = [12, 0xffff, 257];
        let bytes = [12, 0, 255, 255, 1, 1];
        assert_eq!(
            VariationLine::from_words(&words)
                .moves()
                .collect::<Vec<_>>(),
            words
        );
        assert_eq!(
            VariationLine::from_le_bytes(&bytes)
                .unwrap()
                .moves()
                .rev()
                .collect::<Vec<_>>(),
            vec![257, 0xffff, 12]
        );
        assert!(VariationLine::from_le_bytes(&[1]).is_err());
    }
}

#[cfg(all(test, feature = "serde"))]
mod identity_serialization_tests {
    use super::*;
    use crate::query::{Eligibility, RecordKind, Snapshot};
    #[test]
    fn canonical_identity_preserves_native_record_representation() {
        // Bincode serializes enum ordinal, not its Rust discriminant.
        for (index, kind) in [
            RecordKind::Game,
            RecordKind::Analysis,
            RecordKind::GuidingText,
            RecordKind::NonPlayable,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(
                bincode::serialize(&kind).unwrap(),
                (index as u32).to_le_bytes()
            );
            assert_eq!(
                bincode::deserialize::<RecordKind>(&(index as u32).to_le_bytes()).unwrap(),
                kind
            );
        }
        let id = GameId(u64::MAX);
        assert_eq!(bincode::serialize(&id).unwrap(), u64::MAX.to_le_bytes());
        assert_eq!(serde_json::to_string(&id).unwrap(), "18446744073709551615");
        assert_eq!(serde_json::from_str::<GameId>("0").unwrap(), GameId(0));
        let snapshot = Snapshot {
            source: [2; 16],
            generation: u64::MAX,
        };
        let expected = serde_json::json!({"source": vec![2;16], "generation": u64::MAX});
        assert_eq!(serde_json::to_value(snapshot).unwrap(), expected);
        assert_eq!(
            serde_json::from_value::<Snapshot>(expected).unwrap(),
            snapshot
        );
        assert_eq!(
            serde_json::to_string(&RecordKind::Analysis).unwrap(),
            "\"Analysis\""
        );
        assert_eq!(
            serde_json::to_string(&Eligibility::GamesAndAnalysis).unwrap(),
            "\"GamesAndAnalysis\""
        );
    }
}

pub mod read;
/// Shared owned game and record contracts.
pub mod record;

/// Optional typed driver extensions.
pub mod extension;

/// Optional durable database mutation and bulk exchange contracts.
pub mod write;

/// Versioned standard profile and extension discovery.
pub mod profile;

/// Orthogonal record identity and lifecycle inspection.
pub mod lifecycle;

/// Portable selected-field header projections.
pub mod header;
