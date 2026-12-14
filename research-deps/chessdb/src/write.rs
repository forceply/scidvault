//! Optional durable mutation contracts. Read-only engines need not implement
//! these traits; non-transactional or remote writers with ambiguous outcomes
//! must not advertise the atomic durable profile.
use crate::{
    GameId,
    query::Snapshot,
    read::Database,
    record::{Cancel, Game, records::PlayableRecord},
};

/// A logical mutation, never a physical storage instruction.
/// Insert assigns a destination-local ID; replace addresses the ID in the
/// supplied header. Authored operations carry no explicit source attributes;
/// they must not silently discard existing explicit source facts.
/// Explicit-record operations preserve the supplied logical attributes.
/// Drivers validate their supported record kinds and reject unsupported
/// mutations atomically.
#[derive(Clone)]
#[non_exhaustive]
pub enum Mutation {
    Insert(Game),
    Replace(Game),
    InsertRecord(PlayableRecord),
    ReplaceRecord(PlayableRecord),
    Delete(GameId),
}

/// Durable successful batch outcome. Inserted IDs follow insertion order,
/// without entries for replacements or deletions. A no-op replacement may
/// retain the original generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitReceipt {
    pub snapshot: Snapshot,
    pub inserted: Vec<GameId>,
}

/// Caller-generated unique idempotency key scoped to a database lineage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MutationKey(pub [u8; 16]);

/// Optional durable atomic writer, operating on the database handle rather
/// than inside a read transaction. A successful receipt means the batch is
/// durably committed. Error means no effects from the batch were committed.
/// A stale expected snapshot or any invalid mutation rejects the whole batch.
/// Cancellation before the commit boundary rejects the batch; after a
/// successful durable commit the driver returns the receipt, not cancellation.
/// No implicit retry, write transaction lifetime, or threading model.
pub trait DurableBatchWriter: Database {
    /// Maximum accepted batch length for this handle; None means read-only.
    /// This is an admission limit, not a reservation of disk or memory.
    fn max_batch_size(&self) -> Option<std::num::NonZeroUsize>;
    fn commit_batch(
        &self,
        expected: Snapshot,
        mutations: Vec<Mutation>,
        cancel: &Cancel,
    ) -> Result<CommitReceipt, Self::Error>;
}

/// Independently optional durable deduplication. An identical key, original
/// expected snapshot and logical batch may return the original receipt after
/// later commits. Reusing a key with a different request must return conflict.
/// The guarantee is limited to the driver's documented receipt retention.
pub trait IdempotentBatchWriter: DurableBatchWriter {
    fn commit_idempotent(
        &self,
        expected: Snapshot,
        key: MutationKey,
        mutations: Vec<Mutation>,
        cancel: &Cancel,
    ) -> Result<CommitReceipt, Self::Error>;
}

/// Durable committed prefix, not the number of records read or buffered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportReport {
    pub committed: u64,
    pub snapshot: Snapshot,
}

/// A bulk operation can fail after earlier batches have committed. Preserve
/// the committed prefix and original classified error.
#[derive(Debug)]
pub struct ImportFailure<E = crate::record::Error> {
    pub progress: ImportReport,
    pub error: E,
}
impl<E: std::fmt::Display> std::fmt::Display for ImportFailure<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "import stopped after {} committed records: {}",
            self.progress.committed, self.error
        )
    }
}
impl<E: std::error::Error + 'static> std::error::Error for ImportFailure<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
