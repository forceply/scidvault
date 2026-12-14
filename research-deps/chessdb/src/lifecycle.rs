//! Record lifecycle is orthogonal to playable body kind. This module defines
//! portable inventory facts, not an encoding of a driver's physical flags.
use crate::{
    GameId,
    query::{Eligibility, Page, PageRequest, Query, RecordKind},
    read::{ReadRecord, RecordRead, Session},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RecordState {
    #[default]
    Active,
    MarkedDeleted,
    Inactive,
    Unknown,
}

/// A known kind remains known when the record is marked for deletion.
/// Legacy undifferentiated inactive records may have no known body kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordIdentity {
    pub id: GameId,
    pub kind: Option<RecordKind>,
    pub state: RecordState,
}
impl RecordIdentity {
    pub fn is_playable(self) -> bool {
        matches!(self.kind, Some(RecordKind::Game | RecordKind::Analysis))
    }
}

/// Optional identity inspection including readable deleted records. This
/// does not imply restore, mutation, or support for searching deleted bodies.
pub trait RecordIdentityInspection: Session {
    fn record_identity(&self, id: GameId) -> Result<RecordIdentity, Self::Error>;
}

/// Independent lifecycle selection. The default is active records only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum StateSelection {
    #[default]
    Active,
    MarkedDeleted,
    Inactive,
    Unknown,
    Any,
}
impl StateSelection {
    pub fn accepts(self, state: RecordState) -> bool {
        matches!(
            (self, state),
            (Self::Any, _)
                | (Self::Active, RecordState::Active)
                | (Self::MarkedDeleted, RecordState::MarkedDeleted)
                | (Self::Inactive, RecordState::Inactive)
                | (Self::Unknown, RecordState::Unknown)
        )
    }
}
/// Optional access to playable bodies independent of lifecycle. Ordinary
/// active-only read/stream operations need not support deleted records.
/// Returned envelopes explicitly retain state: consumers must reject or
/// explicitly account for state loss if the destination cannot preserve it.
pub trait LifecycleRead: RecordIdentityInspection + RecordRead {
    fn supports_selection(&self, kind: Eligibility, state: StateSelection) -> bool;
    fn browse_selected(
        &self,
        kind: Eligibility,
        state: StateSelection,
        request: &PageRequest,
    ) -> Result<Page, Self::Error>;
    fn read_selected(
        &self,
        id: GameId,
        scratch: &mut Self::Scratch,
    ) -> Result<ReadRecord<Self::Coverage>, Self::Error>;
}
/// Canonical query for lifecycle-aware browsing, sharing the normal cursor binding.
pub fn selection_query(kind: Eligibility, state: StateSelection) -> Query {
    Query::new(crate::query::Expr::True)
        .with_eligibility(kind)
        .with_state(state)
}
