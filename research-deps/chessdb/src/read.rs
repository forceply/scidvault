//! Native read contracts, independent of advanced search and physical storage.
use crate::{
    GameId,
    annotation::Inventory,
    query::{Eligibility, Page, PageRequest, Snapshot},
    record::{Cancel, Error, records::PlayableRecord},
};

/// Stable driver identification, independent of package and format versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverDescriptor {
    namespace: &'static str,
    name: &'static str,
}
impl DriverDescriptor {
    pub const fn new(namespace: &'static str, name: &'static str) -> Self {
        Self { namespace, name }
    }
    pub const fn namespace(self) -> &'static str {
        self.namespace
    }
    pub const fn name(self) -> &'static str {
        self.name
    }
}

/// The actual consistency guarantee, not the persistence of cursor bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Consistency {
    /// The caller must prevent mutation of the source for the session.
    ImmutableByContract,
    /// The engine pins a stable read transaction.
    Transactional,
    /// The engine owns an immutable snapshot of its records.
    ImmutableSnapshot,
}

/// Lifetime of numeric record identities, independent of snapshot consistency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum IdentityLifetime {
    /// IDs are meaningful only in the matching snapshot. A rewrite may reuse IDs.
    Snapshot,
    /// IDs retain their meaning for surviving records in the same source lineage.
    /// Removed IDs must not be reassigned to different records in that lineage.
    SourceLineage,
}
/// Portable error categories. A native error may retain its original cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    Invalid,
    Unsupported,
    Missing,
    Corrupt,
    Unavailable,
    Io,
    Cancelled,
    ResourceLimit,
    Busy,
    Conflict,
    ReadOnly,
    StaleCursor,
    CursorQueryMismatch,
    Internal,
}
pub trait ClassifiedError: std::error::Error {
    fn kind(&self) -> ErrorKind;
}
impl ClassifiedError for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::Invalid(_) => ErrorKind::Invalid,
            Error::Corrupt(_) => ErrorKind::Corrupt,
            Error::Unsupported(_) => ErrorKind::Unsupported,
            Error::ReadOnly => ErrorKind::ReadOnly,
            Error::Conflict => ErrorKind::Conflict,
            Error::Busy => ErrorKind::Busy,
            Error::Cancelled => ErrorKind::Cancelled,
            Error::NotFound => ErrorKind::Missing,
            Error::StaleCursor => ErrorKind::StaleCursor,
            Error::Io(_) => ErrorKind::Io,
            Error::CursorQueryMismatch => ErrorKind::CursorQueryMismatch,
            Error::ResourceLimit => ErrorKind::ResourceLimit,
            Error::Unavailable(_) => ErrorKind::Unavailable,
            Error::Internal(_) => ErrorKind::Internal,
        }
    }
}
impl ClassifiedError for crate::query::QueryError {
    fn kind(&self) -> ErrorKind {
        use crate::query::QueryError as Q;
        match self {
            Q::Invalid(_) => ErrorKind::Invalid,
            Q::Unsupported(_) => ErrorKind::Unsupported,
            Q::Undecodable(_) => ErrorKind::Corrupt,
            Q::Cancelled => ErrorKind::Cancelled,
            Q::StaleCursor => ErrorKind::StaleCursor,
            Q::CursorQueryMismatch => ErrorKind::CursorQueryMismatch,
            Q::SnapshotConflict => ErrorKind::Conflict,
            Q::ResourceLimit => ErrorKind::ResourceLimit,
            Q::Backend(_) => ErrorKind::Internal,
        }
    }
}

/// Common annotation projection facts. A complete *stored* inventory says
/// nothing about the completeness of any proprietary source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CoverageSummary {
    /// No assertion about original source coverage is available.
    StoredLogical,
    /// The source inventory was not established.
    Unspecified,
    /// Counts refer to source items, not individual NAG values.
    NativeSource {
        observed: u64,
        text: u64,
        symbols: u64,
        omitted: u64,
        unresolved_attachments: u64,
        relocated_text: u64,
        language_labels_omitted: u64,
        symbol_roles_omitted: u64,
        decoding_fallback: u64,
        metadata_incomplete: bool,
    },
}
impl CoverageSummary {
    pub fn inventory(self) -> Inventory {
        match self {
            Self::StoredLogical => Inventory::StoredLogical,
            Self::Unspecified => Inventory::Unspecified,
            Self::NativeSource { .. } => Inventory::NativeSource,
        }
    }
}
/// A driver retains its complete native receipt; generic consumers may
/// inspect the portable summary without copying the native details.
pub trait ProjectionCoverage {
    fn summary(&self) -> CoverageSummary;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StoredLogicalCoverage;
impl ProjectionCoverage for StoredLogicalCoverage {
    fn summary(&self) -> CoverageSummary {
        CoverageSummary::StoredLogical
    }
}

/// Record identity is source/session-local; it is not an instruction to
/// preserve the same numeric identifier in a destination database.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReadRecord<C> {
    pub record: PlayableRecord,
    pub coverage: C,
    pub state: crate::lifecycle::RecordState,
}

/// Minimal scoped database session. No materialization, catalogue, query
/// engine, filesystem or owned record error conversion is required.
pub trait Session {
    type Error: ClassifiedError;

    fn driver(&self) -> DriverDescriptor;
    /// Optional capabilities are explicitly advertised. No implicit read profile.
    fn profiles(&self) -> &[crate::profile::SupportedProfile] {
        &[]
    }
    fn extensions(&self) -> &[crate::extension::Descriptor] {
        &[]
    }
    fn snapshot(&self) -> Snapshot;
    fn consistency(&self) -> Consistency;
    /// Conservative default: never assume identity survives a generation change.
    /// Multi-file sources must establish one coherent snapshot of all members.
    fn identity_lifetime(&self) -> IdentityLifetime {
        IdentityLifetime::Snapshot
    }
}

/// Optional ordered active-record browsing, independent of body retrieval.
pub trait RecordBrowse: Session {
    fn supports_eligibility(&self, scope: Eligibility) -> bool;
    /// Counted browsing is optional. The minimum contract is count-free pages.
    fn supports_browse_count(&self, _scope: Eligibility) -> bool {
        false
    }
    fn browse(&self, scope: Eligibility, request: &PageRequest) -> Result<Page, Self::Error>;
}

/// Optional owned playable record access. Scratch and coverage belong here,
/// not on the base session.
pub trait RecordRead: Session {
    type Scratch: Default;
    type Coverage: ProjectionCoverage;
    /// Read an active playable record, including its projection receipt. Nonplayable
    /// identities must not be represented as synthetic games.
    fn read_record(
        &self,
        id: GameId,
        scratch: &mut Self::Scratch,
    ) -> Result<ReadRecord<Self::Coverage>, Self::Error>;
}

/// Scoped acquisition is compatible with native transaction lifetimes.
/// The callback result cannot borrow from the temporary session.
pub trait Database {
    type Error: ClassifiedError;
    type Session<'a>: Session<Error = Self::Error>
    where
        Self: 'a;

    /// Handle-level write capabilities are separate from the read scope.
    fn write_profiles(&self) -> &[crate::profile::SupportedProfile] {
        &[]
    }

    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&Self::Session<'_>) -> Result<T, Self::Error>,
    ) -> Result<T, Self::Error>;
}

/// Optional exact database-derived continuation aggregates.
pub trait OpeningStatistics: Session {
    fn opening_statistics(
        &self,
        query: &crate::query::Query,
        target: &crate::query::ExactPosition,
    ) -> Result<crate::query::OpeningStatistics, Self::Error>;
}
/// Optional ranked first-occurrence rows, independently of aggregate support.
pub trait OpeningRows: Session {
    fn opening_rows(
        &self,
        query: &crate::query::Query,
        target: &crate::query::ExactPosition,
        request: &PageRequest,
    ) -> Result<crate::query::OpeningRows, Self::Error>;
}
/// Optional exact number of selected records reaching the target.
pub trait OpeningCount: Session {
    fn opening_count(
        &self,
        query: &crate::query::Query,
        target: &crate::query::ExactPosition,
    ) -> Result<u64, Self::Error>;
}
/// Composite bound; no additional methods or implementation cost.
pub trait OpeningExplorer: OpeningStatistics + OpeningRows + OpeningCount {}
impl<T: OpeningStatistics + OpeningRows + OpeningCount> OpeningExplorer for T {}

/// Explicit memory and cardinality limits for atomic opening preparation.
///
/// Drivers charge logical retained owned capacity against `max_retained_bytes`
/// and peak construction working capacity (including temporary reallocation
/// coexistence or scratch buffers) against `max_working_bytes`. A failed or
/// cancelled preparation discards all provisional state without publishing a
/// partial handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpeningPreparationLimits {
    pub max_retained_bytes: usize,
    pub max_working_bytes: usize,
    pub max_matches: u64,
}
impl OpeningPreparationLimits {
    pub const DEFAULT_MAX_RETAINED_BYTES: usize = 64 * 1024 * 1024;
    pub const DEFAULT_MAX_WORKING_BYTES: usize = 128 * 1024 * 1024;
    pub const DEFAULT_MAX_MATCHES: u64 = 16_000_000;

    pub const fn new(
        max_retained_bytes: usize,
        max_working_bytes: usize,
        max_matches: u64,
    ) -> Self {
        Self {
            max_retained_bytes,
            max_working_bytes,
            max_matches,
        }
    }
}
impl Default for OpeningPreparationLimits {
    fn default() -> Self {
        Self::new(
            Self::DEFAULT_MAX_RETAINED_BYTES,
            Self::DEFAULT_MAX_WORKING_BYTES,
            Self::DEFAULT_MAX_MATCHES,
        )
    }
}

/// Owned, snapshot-bound prepared opening membership handle.
///
/// Carries no borrow of a temporary [`Session`] and may be retained across
/// separate [`Database::read`] scopes while the source and generation match.
/// Every subsequent read operation requires a live session to enforce snapshot
/// validity, capability checks, metadata projection and cancellation.
pub trait PreparedOpening {
    /// Exact source and generation snapshot captured during preparation.
    fn snapshot(&self) -> Snapshot;
    /// Canonical sort-normalized selection (`Sort::Id`) bound to this handle.
    fn selection(&self) -> &crate::query::Query;
    /// Exact target position bound to this handle.
    fn target(&self) -> &crate::query::ExactPosition;
    /// Logical retained byte capacity owned by this prepared handle.
    fn retained_bytes(&self) -> usize;
}

/// Optional explicit prepared opening explorer
/// ([`crate::profile::Profile::PreparedOpeningExplorer`]).
///
/// Ordinary [`OpeningCount`], [`OpeningStatistics`] and [`OpeningRows`] remain
/// available without preparation, extra allocation or automatic caching.
pub trait PreparedOpeningExplorer: OpeningExplorer {
    type Prepared: PreparedOpening + Send + Sync + 'static;

    /// Materialize or bind exact first-mainline target membership for `query`'s
    /// selection (normalized to `Sort::Id`) within `limits`.
    ///
    /// Preparation validates selection capabilities without decoding unrelated
    /// sort or aggregate fields, and is complete-or-error.
    fn prepare_opening(
        &self,
        query: &crate::query::Query,
        target: &crate::query::ExactPosition,
        limits: OpeningPreparationLimits,
    ) -> Result<Self::Prepared, Self::Error>;

    /// Exact count of matching records in `prepared` after verifying the active
    /// session snapshot (`ErrorKind::StaleCursor` on mismatch) and cancellation.
    fn prepared_opening_count(&self, prepared: &Self::Prepared) -> Result<u64, Self::Error>;

    /// Exact continuation statistics over `prepared` after verifying the active
    /// session snapshot, aggregate field capabilities and cancellation.
    fn prepared_opening_statistics(
        &self,
        prepared: &Self::Prepared,
    ) -> Result<crate::query::OpeningStatistics, Self::Error>;

    /// Bounded ranked page over `prepared` for `query` (supplying the requested
    /// [`crate::query::Sort`]) and `target`.
    ///
    /// Rejects snapshot changes with [`ErrorKind::StaleCursor`] and selection or
    /// target mismatches with [`ErrorKind::CursorQueryMismatch`]. Cursors are
    /// interchangeable with [`OpeningRows::opening_rows`] for the same snapshot,
    /// query (including sort) and target.
    fn prepared_opening_rows(
        &self,
        prepared: &Self::Prepared,
        query: &crate::query::Query,
        target: &crate::query::ExactPosition,
        request: &PageRequest,
    ) -> Result<crate::query::OpeningRows, Self::Error>;
}

/// Optional exact query counting, independent of pagination or ranking.
pub trait SearchCount: Session {
    fn query_count(&self, query: &crate::query::Query) -> Result<u64, Self::Error>;
}

/// Inventory observed during a complete native stream. Counts describe
/// records actually present in the source, not an assumed dense ID range.
/// For a store containing only playable records the other counts are zero.
/// A failed stream never returns this complete catalogue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RecordCatalogue {
    pub active: KindCounts,
    pub marked_deleted: KindCounts,
    pub inactive: KindCounts,
    pub unknown_state: KindCounts,
    pub selected: u64,
}
/// Disjoint body kinds within one lifecycle state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KindCounts {
    pub games: u64,
    pub analysis: u64,
    pub guiding_texts: u64,
    pub nonplayable: u64,
    pub unknown_kind: u64,
}
impl KindCounts {
    pub fn total(&self) -> u128 {
        [
            self.games,
            self.analysis,
            self.guiding_texts,
            self.nonplayable,
            self.unknown_kind,
        ]
        .into_iter()
        .map(u128::from)
        .sum()
    }
}
impl RecordCatalogue {
    pub fn observe(&mut self, kind: crate::query::RecordKind) -> Result<(), Error> {
        self.observe_state(Some(kind), crate::lifecycle::RecordState::Active)
    }
    pub fn observe_state(
        &mut self,
        kind: Option<crate::query::RecordKind>,
        state: crate::lifecycle::RecordState,
    ) -> Result<(), Error> {
        use crate::{lifecycle::RecordState as S, query::RecordKind as K};
        let counts = match state {
            S::Active => &mut self.active,
            S::MarkedDeleted => &mut self.marked_deleted,
            S::Inactive => &mut self.inactive,
            S::Unknown => &mut self.unknown_state,
        };
        let counter = match kind {
            Some(K::Game) => &mut counts.games,
            Some(K::Analysis) => &mut counts.analysis,
            Some(K::GuidingText) => &mut counts.guiding_texts,
            Some(K::NonPlayable) => &mut counts.nonplayable,
            None => &mut counts.unknown_kind,
        };
        *counter = counter.checked_add(1).ok_or(Error::ResourceLimit)?;
        Ok(())
    }
    pub fn delivered(&mut self) -> Result<(), Error> {
        self.selected = self.selected.checked_add(1).ok_or(Error::ResourceLimit)?;
        Ok(())
    }
}

/// Independent failure domains for source/destination visitors. A visitor
/// failure is never reclassified as corruption or I/O of the source.
#[derive(Debug)]
pub enum VisitError<D, V> {
    Request(Error),
    Driver(D),
    Visitor(V),
}
impl<D: std::fmt::Display, V: std::fmt::Display> std::fmt::Display for VisitError<D, V> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Request(e) => write!(f, "request: {e}"),
            Self::Driver(e) => write!(f, "source: {e}"),
            Self::Visitor(e) => write!(f, "visitor: {e}"),
        }
    }
}
impl<D: std::error::Error + 'static, V: std::error::Error + 'static> std::error::Error
    for VisitError<D, V>
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Request(e) => e,
            Self::Driver(e) => e,
            Self::Visitor(e) => e,
        })
    }
}
/// Optional bounded native logical stream. Deliver in ascending source-local
/// ID order, without collecting all IDs or materializing the entire database.
/// Nonplayable records are inventoried but never delivered as games.
/// Unsupported scopes (including guiding-text bodies) fail before delivery.
/// Cancellation and visitor failure stop delivery; a successful callback
/// does not itself imply a durable write at the destination.
pub trait RecordStream: Session {
    type Coverage: ProjectionCoverage;
    fn stream_records<V>(
        &self,
        scope: Eligibility,
        visit: impl FnMut(ReadRecord<Self::Coverage>) -> Result<(), V>,
    ) -> Result<RecordCatalogue, VisitError<Self::Error, V>>;
}

/// Optional typed source opener. Applications own driver selection and source
/// resolution. The source and options may be paths, immutable bytes, remote
/// descriptors, or a driver-specific configuration; no transport is mandated.
pub trait DatabaseDriver {
    type Source;
    type Options;
    type Database: Database;
    fn descriptor(&self) -> DriverDescriptor;
    fn open(
        &self,
        source: Self::Source,
        options: Self::Options,
        cancel: &Cancel,
    ) -> Result<Self::Database, <Self::Database as Database>::Error>;
}
