//! Format-independent annotation predicates and borrowed evidence.
//! An empty, completely decoded source is a definite negative. Unknown
//! kinds/attachments are not evidence of absence.
use crate::query::{QueryError, Result};
use crate::text::{Needle, TextMatch};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Kind {
    Text,
    Symbol,
    ColoredSquare,
    ColoredArrow,
    Training,
    Multimedia,
    PawnStructure,
    PiecePath,
    CriticalPosition,
    Medal,
    Clock,
    Evaluation,
}
/// The inventory a native annotation query actually observes. This is a
/// capability of the reader, not a claim that every item is understood.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Inventory {
    /// No qualified coverage claim.
    #[default]
    Unspecified,
    /// The stored logical representation only. Original source annotations
    /// may have been omitted or transformed by import/export.
    StoredLogical,
    /// The original native annotation inventory available in this snapshot.
    /// Unknown kinds, unresolved attachments and corrupt data retain their
    /// separate truth/error semantics.
    NativeSource,
}
/// Scope applies to annotation attachment, not record eligibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Scope {
    Any,
    Record,
    Initial,
    MainlineMove,
    VariationMove,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Placement {
    Before,
    After,
    Unspecified,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Attachment<'a> {
    Record,
    Initial {
        path: &'a [u32],
    },
    Move {
        path: &'a [u32],
        ply: u32,
        placement: Placement,
    },
    /// A known move attachment whose branch has not been resolved.
    UnresolvedMove {
        stored_index: u32,
        placement: Placement,
    },
    Unknown,
}
/// Membership-only observation of a known native attachment. This
/// deliberately carries no witness coordinates or provenance. Use
/// [Attachment] when delivering actual occurrences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ObservedScope {
    Record,
    Initial,
    MainlineMove,
    VariationMove,
    UnresolvedMove,
    Unknown,
}
impl ObservedScope {
    #[inline]
    pub const fn from_attachment(attachment: Attachment<'_>) -> Self {
        match attachment {
            Attachment::Record => Self::Record,
            Attachment::Initial { .. } => Self::Initial,
            Attachment::Move { path: [], .. } => Self::MainlineMove,
            Attachment::Move { .. } => Self::VariationMove,
            Attachment::UnresolvedMove { .. } => Self::UnresolvedMove,
            Attachment::Unknown => Self::Unknown,
        }
    }
    /// Preserve the attachment-specific three-valued membership semantics.
    #[inline]
    pub const fn matches(self, scope: Scope) -> crate::query::Truth {
        use crate::query::Truth;
        match (scope, self) {
            (Scope::Any, _)
            | (Scope::Record, Self::Record)
            | (Scope::Initial, Self::Initial)
            | (Scope::MainlineMove, Self::MainlineMove)
            | (Scope::VariationMove, Self::VariationMove) => Truth::Yes,
            (_, Self::Unknown)
            | (Scope::MainlineMove | Scope::VariationMove, Self::UnresolvedMove) => Truth::Unknown,
            _ => Truth::No,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value<'a> {
    Text(&'a str),
    Symbol(u16),
    Symbols(&'a [u16]),
    Kind(Kind),
    /// The native item is present, but its logical type is unknown.
    Opaque,
    /// A verified kind outside the current logical vocabulary.
    OtherKnown,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct NativeProvenance<'a> {
    pub format: &'a str,
    pub code: u16,
    pub offset: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AnnotationRef<'a> {
    pub attachment: Attachment<'a>,
    pub value: Value<'a>,
    pub provenance: Option<NativeProvenance<'a>>,
}
impl<'a> NativeProvenance<'a> {
    pub const fn new(format: &'a str, code: u16, offset: u64) -> Self {
        Self {
            format,
            code,
            offset,
        }
    }
}
impl<'a> AnnotationRef<'a> {
    pub const fn new(
        attachment: Attachment<'a>,
        value: Value<'a>,
        provenance: Option<NativeProvenance<'a>>,
    ) -> Self {
        Self {
            attachment,
            value,
            provenance,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Criterion {
    Any,
    Kind(Kind),
    Text { value: String, mode: TextMatch },
    WholeWord(String),
    Symbol(u16),
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Predicate {
    pub scope: Scope,
    pub criterion: Criterion,
}
impl Predicate {
    pub fn new(scope: Scope, criterion: Criterion) -> Self {
        Self { scope, criterion }
    }

    pub fn validate(&self) -> Result<()> {
        match &self.criterion {
            Criterion::Text { value, mode }
                if value.len() > 16384 || Needle::new(value, *mode).is_none() =>
            {
                Err(QueryError::Invalid("blank or oversized annotation text"))
            }
            Criterion::WholeWord(value)
                if value.len() > 16384 || Needle::new(value, TextMatch::Contains).is_none() =>
            {
                Err(QueryError::Invalid("blank or oversized annotation text"))
            }
            Criterion::Symbol(0) => Err(QueryError::Invalid("zero annotation symbol")),
            _ => Ok(()),
        }
    }
}
/// Select payloads needed by the caller. Kind/presence-only readers
/// can skip decoding text or expanding symbol groups. They still validate
/// native framing and must not silently drop undecodable items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Demand {
    pub text: bool,
    pub symbols: bool,
}
impl Demand {
    pub const fn new(text: bool, symbols: bool) -> Self {
        Self { text, symbols }
    }

    pub const NONE: Self = Self {
        text: false,
        symbols: false,
    };

    pub const ALL: Self = Self {
        text: true,
        symbols: true,
    };

    #[inline]
    pub const fn union(self, other: Self) -> Self {
        Self {
            text: self.text || other.text,
            symbols: self.symbols || other.symbols,
        }
    }
}
