//! Experimental native ChessDB session integration. No format/profile is
//! public until independent qualification and owner acceptance.
use crate::{
    logical_reader,
    metadata_projection::HeaderView,
    native_pages::{Accelerator, HeaderEngine},
    search, source,
};
use chessdb::{
    GameId, annotation,
    header::{self, HeaderReader},
    lifecycle::{
        self, LifecycleRead, RecordIdentity, RecordIdentityInspection, RecordState, StateSelection,
    },
    metadata::Field,
    profile::{Profile, SupportedProfile},
    query::{
        self, Cancellation, Capabilities, Eligibility, Expr, Page, PageRequest, Projection, Query,
        QueryError, QueryPages, QueryWitnesses, RecordAtom, RecordKind, Snapshot, Sort, Witness,
    },
    read::{
        Consistency, Database as DatabaseContract, DatabaseDriver, DriverDescriptor, OpeningCount,
        OpeningRows, OpeningStatistics, ReadRecord, RecordBrowse, RecordCatalogue, RecordRead,
        RecordStream, SearchCount, Session as SessionContract, VisitError,
    },
    record::{Cancel, Error},
};
use std::{
    num::NonZeroUsize,
    path::Path,
    sync::{
        Mutex, OnceLock, TryLockError,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};
type Result<T> = std::result::Result<T, Error>;
static NEXT: AtomicU64 = AtomicU64::new(1);
fn source_error(e: source::Error) -> Error {
    match e {
        source::Error::Io(e) => Error::Io(e.to_string()),
        source::Error::Changed => Error::Conflict,
        source::Error::ResourceLimit => Error::ResourceLimit,
        source::Error::UnsupportedFamily => Error::Unsupported("SCID family"),
        source::Error::Codec(crate::codec::Error::ResourceLimit) => Error::ResourceLimit,
        source::Error::Codec(
            crate::codec::Error::UnsupportedVersion | crate::codec::Error::UnsupportedVariant,
        ) => Error::Unsupported("SCID version or variant"),
        source::Error::Codec(e) => Error::Corrupt(e.to_string()),
    }
}
pub struct Database {
    source: source::Source,
    snapshot: Snapshot,
    accelerator: OnceLock<Accelerator>,
    prepare_lock: Mutex<()>,
    reachability: OnceLock<crate::codec::reachability::Certified>,
    reachability_lock: Mutex<()>,
    parallel_lock: Mutex<()>,
}
impl Database {
    pub fn open(path: &Path, limits: source::Limits) -> Result<Self> {
        Self::open_encoded(path, limits, crate::codec::TextEncoding::Utf8)
    }
    pub fn open_encoded(
        path: &Path,
        limits: source::Limits,
        encoding: crate::codec::TextEncoding,
    ) -> Result<Self> {
        let source = source::Source::open_encoded(path, limits, encoding).map_err(source_error)?;
        // Unique within this process; opaque handle-local snapshot namespace,
        // not a content hash or a persistent cursor contract across reopen.
        let clock = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Error::Internal("system clock".into()))?
            .as_nanos() as u64;
        let namespace = clock ^ u64::from(std::process::id()).rotate_left(32);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut bytes = [0u8; 16];
        bytes[..8].copy_from_slice(&namespace.to_le_bytes());
        bytes[8..].copy_from_slice(&id.to_le_bytes());
        Ok(Self {
            source,
            accelerator: OnceLock::new(),
            prepare_lock: Mutex::new(()),
            reachability: OnceLock::new(),
            reachability_lock: Mutex::new(()),
            parallel_lock: Mutex::new(()),
            snapshot: Snapshot {
                source: bytes,
                generation: 0,
            },
        })
    }
}
pub struct Session<'a> {
    source: &'a source::Session<'a>,
    snapshot: Snapshot,
    cancel: &'a Cancel,
    headers: HeaderEngine<'a, 'a>,
    accelerator: &'a OnceLock<Accelerator>,
    prepare_lock: &'a Mutex<()>,
    reachability: &'a OnceLock<crate::codec::reachability::Certified>,
    reachability_lock: &'a Mutex<()>,
    parallel_lock: &'a Mutex<()>,
}
#[derive(Default)]
pub struct Scratch {
    raw: source::Scratch,
    projection: logical_reader::Scratch,
}
impl DatabaseContract for Database {
    type Error = Error;
    type Session<'a> = Session<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&Self::Session<'_>) -> Result<T>,
    ) -> Result<T> {
        cancel.check()?;
        self.source
            .read(|native| {
                let session = Session {
                    source: native,
                    snapshot: self.snapshot,
                    cancel,
                    headers: HeaderEngine::new(native.index(), native.names(), self.snapshot),
                    accelerator: &self.accelerator,
                    prepare_lock: &self.prepare_lock,
                    reachability: &self.reachability,
                    reachability_lock: &self.reachability_lock,
                    parallel_lock: &self.parallel_lock,
                };
                // The callback may intentionally observe and handle cancellation.
                // Source still checks its stamps after the callback returns.
                Ok(operation(&session))
            })
            .map_err(source_error)?
    }
}
const PROFILES: [SupportedProfile; 11] = [
    SupportedProfile::experimental(Profile::RecordBrowse),
    SupportedProfile::experimental(Profile::RecordRead),
    SupportedProfile::experimental(Profile::HeaderProjection),
    SupportedProfile::experimental(Profile::LifecycleRead),
    SupportedProfile::experimental(Profile::QueryPages),
    SupportedProfile::experimental(Profile::QueryWitnesses),
    SupportedProfile::experimental(Profile::RecordStream),
    SupportedProfile::experimental(Profile::QueryCount),
    SupportedProfile::experimental(Profile::OpeningStatistics),
    SupportedProfile::experimental(Profile::OpeningRows),
    SupportedProfile::experimental(Profile::OpeningCount),
];
fn selection(scope: Eligibility) -> Result<()> {
    if scope == Eligibility::Games {
        Ok(())
    } else {
        Err(Error::Unsupported("SCID record eligibility"))
    }
}
impl Session<'_> {
    fn slot(&self, id: GameId) -> Result<usize> {
        let i = usize::try_from(id.0).map_err(|_| Error::NotFound)?;
        if i >= self.source.len() {
            return Err(Error::NotFound);
        }
        Ok(i)
    }
    fn header(&self, id: GameId) -> Result<crate::codec::IndexRecord<'_>> {
        self.source.header(self.slot(id)?).ok_or(Error::NotFound)
    }
    fn state(&self, id: GameId) -> Result<RecordState> {
        Ok(HeaderView::new(self.header(id)?, self.source.names()).state())
    }
    /// Explicit budgeted construction, retained for the immutable handle.
    /// No accelerator lock or cache allocation on the query path; concurrent preparation
    /// returns retryable Busy instead of duplicating a large allocation.
    pub fn prepare_postings(&self, max_bytes: usize) -> Result<()> {
        self.cancel.check()?;
        let fits = |a: &Accelerator| {
            if a.bytes() <= max_bytes {
                Ok(())
            } else {
                Err(Error::ResourceLimit)
            }
        };
        if let Some(a) = self.accelerator.get() {
            return fits(a);
        }
        let _guard = self.prepare_lock.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Error::Busy,
            TryLockError::Poisoned(_) => Error::Internal("accelerator preparation lock".into()),
        })?;
        if let Some(a) = self.accelerator.get() {
            return fits(a);
        }
        let stopped = || self.cancel.check().is_err();
        let a = Accelerator::build(
            self.source.index(),
            self.source.names(),
            max_bytes,
            Cancellation(Some(&stopped)),
        )?;
        self.cancel.check()?;
        self.accelerator
            .set(a)
            .map_err(|_| Error::Internal("accelerator already initialized".into()))
    }
    pub fn accelerator_bytes(&self) -> usize {
        self.accelerator.get().map_or(0, Accelerator::bytes)
    }
    /// Explicit full physical validation; mismatched/custom rows remain
    /// unpruned, malformed bodies fail preparation without publishing.
    pub fn prepare_reachability(&self, max_bytes: usize) -> Result<()> {
        self.prepare_reachability_with_workers(max_bytes, 1)
    }
    /// Experimental bounded parallel preparation. Disjoint bitmap words
    /// are filled in place, and no certificate is published on any failure.
    pub fn prepare_reachability_with_workers(
        &self,
        max_bytes: usize,
        workers: usize,
    ) -> Result<()> {
        self.cancel.check()?;
        if !(1..=8).contains(&workers) {
            return Err(Error::Invalid("parallel worker count must be 1..8".into()));
        }
        let fits = |a: &crate::codec::reachability::Certified| {
            if a.bytes() <= max_bytes {
                Ok(())
            } else {
                Err(Error::ResourceLimit)
            }
        };
        if let Some(a) = self.reachability.get() {
            return fits(a);
        }
        let _guard = self.reachability_lock.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Error::Busy,
            TryLockError::Poisoned(_) => Error::Internal("reachability preparation lock".into()),
        })?;
        if let Some(a) = self.reachability.get() {
            return fits(a);
        }
        let map = |e: crate::codec::Error| match e {
            crate::codec::Error::Cancelled => Error::Cancelled,
            crate::codec::Error::ResourceLimit => Error::ResourceLimit,
            e => Error::Corrupt(e.to_string()),
        };
        let mut certified =
            crate::codec::reachability::Certified::new(self.source.len(), max_bytes)
                .map_err(map)?;
        if workers == 1 || self.source.len() <= 64 {
            let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
            let mut scratch = crate::codec::Scratch::default();
            let stop = || self.cancel.check().is_err();
            for i in 0..self.source.len() {
                self.cancel.check()?;
                let h = self.source.header(i).ok_or(Error::NotFound)?;
                if h.flags() & 8 != 0 {
                    continue;
                }
                let body = reader.record_bytes(i).map_err(source_error)?;
                certified
                    .verify(i, h, body, &mut scratch, Some(&stop))
                    .map_err(map)?;
            }
        } else {
            // Share the admission gate with expensive parallel query counts.
            let _parallel = self.parallel_lock.try_lock().map_err(|e| match e {
                TryLockError::WouldBlock => Error::Busy,
                TryLockError::Poisoned(_) => Error::Internal("parallel admission lock".into()),
            })?;
            let words = certified.words_mut();
            let chunk = words.len().div_ceil(workers);
            let stop = || self.cancel.check().is_err();
            let stop = &stop;
            std::thread::scope(|scope| -> Result<()> {
                let mut handles = Vec::new();
                handles
                    .try_reserve_exact(workers)
                    .map_err(|_| Error::ResourceLimit)?;
                let mut spawn_error = None;
                for (part, words) in words.chunks_mut(chunk).enumerate() {
                    let start_word = part * chunk;
                    match std::thread::Builder::new()
                        .stack_size(2 << 20)
                        .spawn_scoped(scope, move || -> Result<()> {
                            let mut reader =
                                self.source.sequential(1 << 20).map_err(source_error)?;
                            let mut scratch = crate::codec::Scratch::default();
                            for (j, word) in words.iter_mut().enumerate() {
                                let start = (start_word + j) * 64;
                                for i in start..(start + 64).min(self.source.len()) {
                                    self.cancel.check()?;
                                    let h = self.source.header(i).ok_or(Error::NotFound)?;
                                    if h.flags() & 8 != 0 {
                                        continue;
                                    }
                                    let body = reader.record_bytes(i).map_err(source_error)?;
                                    if crate::codec::reachability::verify_signature(
                                        h,
                                        body,
                                        &mut scratch,
                                        Some(stop),
                                    )
                                    .map_err(map)?
                                    {
                                        *word |= 1u64 << (i % 64);
                                    }
                                }
                            }
                            self.cancel.check()?;
                            Ok(())
                        }) {
                        Ok(h) => handles.push(h),
                        Err(e) => {
                            spawn_error = Some(Error::Unavailable(e.to_string()));
                            break;
                        }
                    }
                }
                let mut result = Ok(());
                for h in handles {
                    let r = h.join().unwrap_or_else(|_| {
                        Err(Error::Internal(
                            "parallel verification worker panicked".into(),
                        ))
                    });
                    if result.is_ok() {
                        result = r;
                    }
                }
                self.cancel.check()?;
                if let Some(e) = spawn_error {
                    return Err(e);
                }
                result
            })?;
            certified.recount();
        }
        self.cancel.check()?;
        self.reachability
            .set(certified)
            .map_err(|_| Error::Internal("reachability already initialized".into()))
    }
    pub fn reachability_info(&self) -> Option<(usize, usize)> {
        self.reachability.get().map(|a| (a.count(), a.bytes()))
    }
    /// Experimental exact-count parallelism only. No automatic worker
    /// selection, no parallel count-free pages and no independent query
    /// evaluator. All workers borrow the same immutable scoped source.
    /// Worker count bounds windows (1 MiB each) and thread stacks;
    /// ordinary per-record decoder scratch remains additional.
    pub fn query_count_parallel(&self, query: &Query, workers: usize) -> Result<u64> {
        self.cancel.check()?;
        if !(1..=8).contains(&workers) {
            return Err(Error::Invalid("parallel worker count must be 1..8".into()));
        }
        if workers == 1 || self.source.len() < 2 {
            return self.query_count(query);
        }
        let query = query.clone().with_sort(Sort::Id);
        query::validate_capabilities(&query, &self.capabilities())?;
        PageRequest::count_only().validated_boundary(self.snapshot, &query, None)?;
        let plan = search::compile(&query)?;
        // Cheap metadata paths and prepared exact searches already have
        // dedicated serial accelerators. Do not bypass those fast paths.
        if !plan.needs_body() || self.reachability.get().is_some() && plan.exact_target().is_some()
        {
            return self.query_count(&query);
        }
        let _guard = self.parallel_lock.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Error::Busy,
            TryLockError::Poisoned(_) => Error::Internal("parallel admission lock".into()),
        })?;
        let workers = workers.min(self.source.len());
        let chunk = self.source.len().div_ceil(workers);
        let stopped = || self.cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        let plan = &plan;
        std::thread::scope(|scope| -> Result<u64> {
            let mut handles = Vec::new();
            handles
                .try_reserve_exact(workers)
                .map_err(|_| Error::ResourceLimit)?;
            let mut spawn_error = None;
            for start in (0..self.source.len()).step_by(chunk) {
                let end = start.saturating_add(chunk).min(self.source.len());
                match std::thread::Builder::new()
                    .stack_size(2 << 20)
                    .spawn_scoped(scope, move || -> Result<u64> {
                        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
                        let mut executor = search::Executor::new(plan);
                        let mut count = 0u64;
                        for i in start..end {
                            cancel.check()?;
                            let h = self.source.header(i).ok_or(Error::NotFound)?;
                            count += u64::from(native_membership(
                                i,
                                h,
                                self.source.names(),
                                &mut reader,
                                &mut executor,
                                cancel,
                            )?);
                        }
                        cancel.check()?;
                        Ok(count)
                    }) {
                    Ok(handle) => handles.push(handle),
                    Err(e) => {
                        spawn_error = Some(Error::Unavailable(e.to_string()));
                        break;
                    }
                }
            }
            // Always join every worker. Ordered range results preserve the
            // first data error in record order, not whichever worker wins.
            let mut total = Ok(0u64);
            for handle in handles {
                let result = handle.join().unwrap_or_else(|_| {
                    Err(Error::Internal("parallel replay worker panicked".into()))
                });
                if total.is_ok() {
                    total = total.and_then(|n| {
                        result.and_then(|m| n.checked_add(m).ok_or(Error::ResourceLimit))
                    });
                }
            }
            self.cancel.check()?;
            if let Some(e) = spawn_error {
                return Err(e);
            }
            total
        })
    }
    fn ordered(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
        mut selected: impl FnMut(usize) -> Result<bool>,
    ) -> Result<Page> {
        if query.sort() != Sort::Id {
            let mut ranked = crate::ranking::Ranked::new(self.snapshot, query, request, None)?;
            for i in 0..self.source.len() {
                cancel.check()?;
                if !selected(i)? {
                    continue;
                }
                if request.is_count_only() {
                    ranked.count()?;
                } else {
                    let id = GameId(i as u64);
                    let h = self.source.header(i).ok_or(Error::NotFound)?;
                    ranked.push(
                        query
                            .sort()
                            .key(id, &HeaderView::new(h, self.source.names()))?,
                        (),
                    )?;
                }
            }
            cancel.check()?;
            return Ok(ranked.finish()?.0);
        }
        let after = request
            .validated_boundary(self.snapshot, query, None)?
            .map(|k| k.id().0);
        let start = if request.wants_total() {
            0
        } else {
            after.map_or(0, |id| {
                usize::try_from(id.saturating_add(1)).unwrap_or(usize::MAX)
            })
        };
        let mut keys = Vec::new();
        keys.try_reserve_exact(request.limit())
            .map_err(|_| Error::ResourceLimit)?;
        let mut total = 0u64;
        let mut more = false;
        for i in start..self.source.len() {
            cancel.check()?;
            if !selected(i)? {
                continue;
            }
            if request.wants_total() {
                total += 1;
            }
            if request.is_count_only() || after.is_some_and(|a| i as u64 <= a) {
                continue;
            }
            if keys.len() == request.limit() {
                more = true;
                if !request.wants_total() {
                    break;
                }
            } else {
                let h = self.source.header(i).ok_or(Error::NotFound)?;
                keys.push(
                    Sort::Id.key(GameId(i as u64), &HeaderView::new(h, self.source.names()))?,
                );
            }
        }
        cancel.check()?;
        Ok(request.finish_ordered(
            self.snapshot,
            query,
            None,
            &keys,
            more,
            request.wants_total().then_some(total),
        )?)
    }
    fn read_any(
        &self,
        id: GameId,
        scratch: &mut Scratch,
    ) -> Result<ReadRecord<logical_reader::Coverage>> {
        self.cancel.check()?;
        let h = self.header(id)?;
        let state = HeaderView::new(h, self.source.names()).state();
        let body = self
            .source
            .record_bytes(self.slot(id)?, &mut scratch.raw)
            .map_err(source_error)?;
        let (record, coverage) = logical_reader::project(
            id,
            self.snapshot,
            h,
            self.source.names(),
            body,
            &mut scratch.projection,
            self.cancel,
        )?;
        Ok(ReadRecord {
            record,
            coverage,
            state,
        })
    }
}
impl SessionContract for Session<'_> {
    type Error = Error;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("forceply.scidvault", "ScidVault")
    }
    fn profiles(&self) -> &[SupportedProfile] {
        &PROFILES
    }
    fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableByContract
    }
}
impl RecordBrowse for Session<'_> {
    fn supports_eligibility(&self, scope: Eligibility) -> bool {
        scope == Eligibility::Games
    }
    fn supports_browse_count(&self, scope: Eligibility) -> bool {
        self.supports_eligibility(scope)
    }
    fn browse(&self, scope: Eligibility, request: &PageRequest) -> Result<Page> {
        self.browse_selected(scope, StateSelection::Active, request)
    }
}
impl RecordRead for Session<'_> {
    type Scratch = Scratch;
    type Coverage = logical_reader::Coverage;
    fn read_record(&self, id: GameId, scratch: &mut Scratch) -> Result<ReadRecord<Self::Coverage>> {
        if self.state(id)? != RecordState::Active {
            return Err(Error::NotFound);
        }
        self.read_any(id, scratch)
    }
}
impl HeaderReader for Session<'_> {
    fn field_origin(&self, field: Field) -> Option<header::Origin> {
        search::MainlineCaps
            .field(field)
            .then_some(header::Origin::Indexed)
    }
    fn max_header_batch(&self) -> NonZeroUsize {
        NonZeroUsize::new(4096).unwrap()
    }
    fn visit_headers<V: header::Visitor>(
        &self,
        request: header::Request<'_>,
        visitor: &mut V,
    ) -> std::result::Result<(), VisitError<Error, V::Error>> {
        request.validate(self).map_err(VisitError::Request)?;
        self.cancel.check().map_err(VisitError::Driver)?;
        for &id in request.ids {
            self.cancel.check().map_err(VisitError::Driver)?;
            let h = HeaderView::new(
                self.header(id).map_err(VisitError::Driver)?,
                self.source.names(),
            );
            visitor
                .header(id, header::Projection::new(request.fields, &h))
                .map_err(VisitError::Visitor)?;
        }
        self.cancel.check().map_err(VisitError::Driver)
    }
}
impl RecordIdentityInspection for Session<'_> {
    fn record_identity(&self, id: GameId) -> Result<RecordIdentity> {
        self.cancel.check()?;
        Ok(RecordIdentity {
            id,
            kind: Some(RecordKind::Game),
            state: self.state(id)?,
        })
    }
}
impl LifecycleRead for Session<'_> {
    fn supports_selection(&self, kind: Eligibility, state: StateSelection) -> bool {
        self.supports_eligibility(kind)
            && matches!(
                state,
                StateSelection::Active | StateSelection::MarkedDeleted | StateSelection::Any
            )
    }
    fn browse_selected(
        &self,
        kind: Eligibility,
        state: StateSelection,
        request: &PageRequest,
    ) -> Result<Page> {
        selection(kind)?;
        if !self.supports_selection(kind, state) {
            return Err(Error::Unsupported("SCID lifecycle selection"));
        }
        let query = lifecycle::selection_query(kind, state);
        let stopped = || self.cancel.check().is_err();
        self.ordered(&query, request, Cancellation(Some(&stopped)), |i| {
            Ok(state.accepts(self.state(GameId(i as u64))?))
        })
    }
    fn read_selected(
        &self,
        id: GameId,
        scratch: &mut Scratch,
    ) -> Result<ReadRecord<Self::Coverage>> {
        self.read_any(id, scratch)
    }
}
struct SessionCaps {
    witnesses: bool,
}
impl Capabilities for SessionCaps {
    fn field(&self, f: Field) -> bool {
        search::MainlineCaps.field(f)
    }
    fn eco_scheme(&self, s: chessdb::metadata::EcoScheme) -> bool {
        search::MainlineCaps.eco_scheme(s)
    }
    fn eligibility(&self, s: Eligibility) -> bool {
        search::MainlineCaps.eligibility(s)
    }
    fn state(&self, s: StateSelection) -> bool {
        search::MainlineCaps.state(s)
    }
    fn sort(&self, s: Sort) -> bool {
        search::MainlineCaps.sort(s)
    }
    fn projection(&self, p: Projection) -> bool {
        if self.witnesses {
            matches!(
                p,
                Projection::FirstWitnessPerClause | Projection::AllWitnesses
            )
        } else {
            p == Projection::Ids
        }
    }
    fn record_atom(&self, a: &RecordAtom) -> bool {
        search::MainlineCaps.record_atom(a)
    }
    fn board_atom(&self, a: &query::BoardAtom) -> bool {
        search::MainlineCaps.board_atom(a)
    }
    fn variation_scope(&self, s: query::VariationScope) -> bool {
        search::MainlineCaps.variation_scope(s)
    }
    fn annotation_inventory(&self) -> annotation::Inventory {
        search::MainlineCaps.annotation_inventory()
    }
    fn annotation(&self, p: &annotation::Predicate) -> bool {
        search::MainlineCaps.annotation(p)
    }
}
impl QueryPages for Session<'_> {
    fn capabilities(&self) -> impl Capabilities + '_ {
        SessionCaps { witnesses: false }
    }
    fn page(&self, query: &Query, request: &PageRequest, cancel: Cancellation<'_>) -> Result<Page> {
        let stopped = || self.cancel.check().is_err() || cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        cancel.check()?;
        query::validate_capabilities(query, &self.capabilities())?;
        if matches!(query.expression(), Expr::True) {
            return self.ordered(query, request, cancel, |i| {
                Ok(self.state(GameId(i as u64))? == RecordState::Active)
            });
        }
        if let Some(page) =
            self.headers
                .page_with_accelerator(query, request, cancel, self.accelerator.get())?
        {
            return Ok(page);
        }
        let plan = search::compile(query)?;
        // The existing exact specialization is selected once per query.
        // It is a validated unbounded, mainline, relative existential
        // with ID projection, so it needs neither the generic replay
        // executor's buffers nor per-record plan dispatch.
        if let Some(target) = plan.exact_target() {
            let certified = self
                .reachability
                .get()
                .map(|bits| (bits, crate::codec::reachability::Probe::new(target)));
            let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
            let mut scratch = crate::codec::Scratch::default();
            return self.ordered(query, request, cancel, |i| {
                let h = self.source.header(i).ok_or(Error::NotFound)?;
                if h.flags() & 8 != 0 {
                    return Ok(false);
                }
                if let Some((bits, probe)) = certified
                    && let Some(yes) = bits.membership(i, h, probe)
                {
                    return Ok(yes);
                }
                let body = reader.record_bytes(i).map_err(source_error)?;
                if certified.is_some_and(|(bits, _)| bits.contains(i)) {
                    Ok(search::native_exact_certified(
                        body,
                        target,
                        &mut scratch,
                        cancel,
                    )?)
                } else {
                    // Unprepared records must still validate their entire
                    // move tree, including any suffix after a positive hit.
                    Ok(search::native_exact_body(
                        body,
                        target,
                        &mut scratch,
                        cancel,
                    )?)
                }
            });
        }
        let mut executor = search::Executor::new(&plan);
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        self.ordered(query, request, cancel, |i| {
            let h = self.source.header(i).ok_or(Error::NotFound)?;
            native_membership(
                i,
                h,
                self.source.names(),
                &mut reader,
                &mut executor,
                cancel,
            )
        })
    }
}
#[inline]
fn native_membership(
    i: usize,
    h: crate::codec::IndexRecord<'_>,
    names: &crate::codec::Names,
    reader: &mut source::Sequential<'_, '_>,
    executor: &mut search::Executor<'_>,
    cancel: Cancellation<'_>,
) -> Result<bool> {
    let mut io_error = None;
    let r = executor.matches(
        GameId(i as u64),
        h,
        names,
        || match reader.record_bytes(i) {
            Ok(body) => Ok(body),
            Err(e) => {
                io_error = Some(e);
                Err(QueryError::Backend("SCID body read"))
            }
        },
        cancel,
    );
    if let Some(e) = io_error {
        return Err(source_error(e));
    }
    Ok(r?)
}

impl QueryWitnesses for Session<'_> {
    fn witness_capabilities(&self) -> impl Capabilities + '_ {
        SessionCaps { witnesses: true }
    }
    fn record_witnesses(
        &self,
        id: GameId,
        query: &Query,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Vec<Witness>>> {
        let stopped = || self.cancel.check().is_err() || cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        cancel.check()?;
        query::validate_capabilities(query, &self.witness_capabilities())?;
        let slot = self.slot(id)?;
        let h = self.header(id)?;
        let plan = search::compile(query)?;
        let mut executor = search::Executor::new(&plan);
        let mut scratch = source::Scratch::default();
        let mut io_error = None;
        let r = executor.evaluate(
            id,
            h,
            self.source.names(),
            || match self.source.record_bytes(slot, &mut scratch) {
                Ok(b) => Ok(b),
                Err(e) => {
                    io_error = Some(e);
                    Err(QueryError::Backend("SCID body read"))
                }
            },
            cancel,
        );
        if let Some(e) = io_error {
            return Err(source_error(e));
        }
        let (yes, witnesses) = r?;
        cancel.check()?;
        Ok(yes.then(|| witnesses.to_vec()))
    }
}

pub struct Driver;
impl DatabaseDriver for Driver {
    type Source = std::path::PathBuf;
    type Options = source::Limits;
    type Database = Database;
    fn descriptor(&self) -> DriverDescriptor {
        DriverDescriptor::new("forceply.scidvault", "ScidVault")
    }
    fn open(
        &self,
        source: Self::Source,
        options: Self::Options,
        cancel: &Cancel,
    ) -> Result<Database> {
        cancel.check()?;
        let db = Database::open(&source, options)?;
        cancel.check()?;
        Ok(db)
    }
}
impl RecordStream for Session<'_> {
    type Coverage = logical_reader::Coverage;
    fn stream_records<V>(
        &self,
        scope: Eligibility,
        mut visit: impl FnMut(ReadRecord<Self::Coverage>) -> std::result::Result<(), V>,
    ) -> std::result::Result<RecordCatalogue, VisitError<Error, V>> {
        selection(scope).map_err(VisitError::Request)?;
        self.cancel.check().map_err(VisitError::Driver)?;
        let mut catalogue = RecordCatalogue::default();
        let mut reader = self
            .source
            .sequential(1 << 20)
            .map_err(source_error)
            .map_err(VisitError::Driver)?;
        let mut scratch = logical_reader::Scratch::default();
        for i in 0..self.source.len() {
            self.cancel.check().map_err(VisitError::Driver)?;
            let id = GameId(i as u64);
            let h = self
                .source
                .header(i)
                .ok_or(Error::NotFound)
                .map_err(VisitError::Driver)?;
            let state = HeaderView::new(h, self.source.names()).state();
            catalogue
                .observe_state(Some(RecordKind::Game), state)
                .map_err(VisitError::Driver)?;
            if state != RecordState::Active {
                continue;
            }
            let body = reader
                .record_bytes(i)
                .map_err(source_error)
                .map_err(VisitError::Driver)?;
            let (record, coverage) = logical_reader::project(
                id,
                self.snapshot,
                h,
                self.source.names(),
                body,
                &mut scratch,
                self.cancel,
            )
            .map_err(VisitError::Driver)?;
            visit(ReadRecord {
                record,
                coverage,
                state,
            })
            .map_err(VisitError::Visitor)?;
            catalogue.delivered().map_err(VisitError::Driver)?;
        }
        self.cancel.check().map_err(VisitError::Driver)?;
        Ok(catalogue)
    }
}
impl SearchCount for Session<'_> {
    fn query_count(&self, query: &Query) -> Result<u64> {
        let query = query.clone().with_sort(Sort::Id);
        self.page(&query, &PageRequest::count_only(), Cancellation::default())?
            .exact_total
            .ok_or(Error::Internal("SCID count".into()))
    }
}
impl Session<'_> {
    /// Reuse borrowed metadata posting candidates where exact native
    /// resolution is available. Otherwise preserve shared metadata evaluation
    /// and error order. No intermediate result vector or repeated name fold.
    fn visit_opening_candidates(
        &self,
        query: &Query,
        start: usize,
        cancel: Cancellation<'_>,
        mut visit: impl FnMut(usize, crate::codec::IndexRecord<'_>) -> Result<bool>,
    ) -> Result<()> {
        cancel.check()?;
        let selection = crate::opening::Selection::new(query)?;
        if let Some(candidates) = self
            .headers
            .candidates(query, self.accelerator.get(), cancel)?
        {
            let mut cursor = candidates.from(start);
            while let Some(id) = cursor.next(cancel)? {
                let i = id as usize;
                let h = self.source.header(i).ok_or(Error::NotFound)?;
                if !visit(i, h)? {
                    break;
                }
            }
        } else {
            let mut text = String::new();
            for i in start..self.source.len() {
                cancel.check()?;
                let h = self.source.header(i).ok_or(Error::NotFound)?;
                if selection.accepts(h, self.source.names(), &mut text)? && !visit(i, h)? {
                    break;
                }
            }
        }
        cancel.check()?;
        Ok(())
    }
    /// One actual first-mainline row for each qualifying record. No
    /// positive proof is substituted for a continuation-bearing row.
    fn visit_opening(
        &self,
        query: &Query,
        target: &query::ExactPosition,
        start: usize,
        mut visit: impl FnMut(query::ExplorerRow, HeaderView<'_>) -> Result<bool>,
    ) -> Result<()> {
        self.cancel.check()?;
        let certified = self
            .reachability
            .get()
            .map(|bits| (bits, crate::codec::reachability::Probe::new(target)));
        let mut scratch = crate::codec::Scratch::default();
        let stopped = || self.cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        self.visit_opening_candidates(query, start, cancel, |i, h| {
            if let Some((bits, probe)) = certified
                && bits.excludes(i, h, probe)
            {
                return Ok(true);
            }
            let body = reader.record_bytes(i).map_err(source_error)?;
            let row = if certified.is_some_and(|(bits, _)| bits.contains(i)) {
                crate::opening::first_certified(
                    GameId(i as u64),
                    body,
                    target,
                    &mut scratch,
                    cancel,
                )?
            } else {
                crate::opening::first(GameId(i as u64), body, target, &mut scratch, cancel)?
            };
            match row {
                Some(row) => visit(row, HeaderView::new(h, self.source.names())),
                None => Ok(true),
            }
        })
    }
}
impl OpeningStatistics for Session<'_> {
    fn opening_statistics(
        &self,
        query: &Query,
        target: &query::ExactPosition,
    ) -> Result<query::OpeningStatistics> {
        let selection = query.clone().with_sort(Sort::Id);
        let mut continuations =
            std::collections::BTreeMap::<Option<u16>, query::ExplorerStats>::new();
        let mut total = 0u64;
        self.visit_opening(&selection, target, 0, |row, header| {
            continuations
                .entry(row.next)
                .or_default()
                .observe(&header)?;
            total = total.checked_add(1).ok_or(Error::ResourceLimit)?;
            Ok(true)
        })?;
        Ok(query::OpeningStatistics {
            snapshot: self.snapshot,
            selection,
            target: target.clone(),
            continuations,
            total,
        })
    }
}
impl OpeningCount for Session<'_> {
    fn opening_count(&self, query: &Query, target: &query::ExactPosition) -> Result<u64> {
        let selection = query.clone().with_sort(Sort::Id);
        let mut total = 0u64;
        let stopped = || self.cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        let certified = self
            .reachability
            .get()
            .map(|bits| (bits, crate::codec::reachability::Probe::new(target)));
        let mut scratch = crate::codec::Scratch::default();
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        self.visit_opening_candidates(&selection, 0, cancel, |i, h| {
            let known = certified.and_then(|(bits, probe)| bits.membership(i, h, probe));
            let yes = match known {
                Some(yes) => yes,
                None => {
                    let body = reader.record_bytes(i).map_err(source_error)?;
                    if certified.is_some_and(|(bits, _)| bits.contains(i)) {
                        search::native_exact_certified(body, target, &mut scratch, cancel)?
                    } else {
                        crate::opening::membership(body, target, &mut scratch, cancel)?
                    }
                }
            };
            if yes {
                total = total.checked_add(1).ok_or(Error::ResourceLimit)?;
            }
            Ok(true)
        })?;
        Ok(total)
    }
}
impl OpeningRows for Session<'_> {
    fn opening_rows(
        &self,
        query: &Query,
        target: &query::ExactPosition,
        request: &PageRequest,
    ) -> Result<query::OpeningRows> {
        if query.sort() != Sort::Id {
            let mut ranked =
                crate::ranking::Ranked::new(self.snapshot, query, request, Some(target))?;
            self.visit_opening(query, target, 0, |row, header| {
                if request.is_count_only() {
                    ranked.count()?;
                } else {
                    ranked.push(query.sort().key(row.id, &header)?, row)?;
                }
                Ok(true)
            })?;
            let (page, rows) = ranked.finish()?;
            return Ok(query::OpeningRows {
                snapshot: self.snapshot,
                rows,
                page,
            });
        }
        let after = request
            .validated_boundary(self.snapshot, query, Some(target))?
            .map(|k| k.id().0);
        let start = if request.wants_total() {
            0
        } else {
            after.map_or(0, |id| {
                usize::try_from(id.saturating_add(1)).unwrap_or(usize::MAX)
            })
        };
        let mut keys = Vec::new();
        let mut rows = Vec::new();
        keys.try_reserve_exact(request.limit())
            .map_err(|_| Error::ResourceLimit)?;
        rows.try_reserve_exact(request.limit())
            .map_err(|_| Error::ResourceLimit)?;
        let mut total = 0u64;
        let mut more = false;
        self.visit_opening(query, target, start, |row, header| {
            if request.wants_total() {
                total += 1;
            }
            if request.is_count_only() || after.is_some_and(|a| row.id.0 <= a) {
                return Ok(true);
            }
            if rows.len() == request.limit() {
                more = true;
                return Ok(request.wants_total());
            }
            keys.push(Sort::Id.key(row.id, &header)?);
            rows.push(row);
            Ok(true)
        })?;
        let page = request.finish_ordered(
            self.snapshot,
            query,
            Some(target),
            &keys,
            more,
            request.wants_total().then_some(total),
        )?;
        Ok(query::OpeningRows {
            snapshot: self.snapshot,
            rows,
            page,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::{
        MoveNumbering,
        metadata::{Fact, PartialDate, Score, TextField},
        query::{BoardAtom, ExactPosition, PositionSearch, VariationScope, Window},
        read::ProjectionCoverage,
        record::{
            Annotation, Entity, Game, Header, Line, Node, Start,
            records::{PlayableRecord, RecordAttributes},
        },
    };
    #[test]
    fn parallel_preparation_matches_every_certificate_and_discards_failures() {
        let tmp = Temp(std::env::temp_dir().join(format!(
            "scidvault-parallel-prepare-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        let g = game();
        let cancel = Cancel::default();
        crate::codec::logical_writer::create4(&tmp.0, (0..193).map(|_| Ok(&g)), &cancel).unwrap();
        let p = tmp.0.join("database.si4");
        let limits = source::Limits {
            index_bytes: 1 << 20,
            name_bytes: 1 << 20,
        };
        let mut raw = std::fs::read(&p).unwrap();
        raw[182 + 64 * 47 + 8] |= 8; // deleted
        raw[182 + 128 * 47 + 38] ^= 1; // mismatched native signature
        std::fs::write(&p, &raw).unwrap();
        let serial = Database::open(&p, limits).unwrap();
        serial
            .read(&cancel, |s| s.prepare_reachability(32))
            .unwrap();
        let expected = serial.reachability.get().unwrap();
        for w in [2, 4, 8] {
            let db = Database::open(&p, limits).unwrap();
            db.read(&cancel, |s| {
                assert_eq!(
                    s.prepare_reachability_with_workers(31, w),
                    Err(Error::ResourceLimit)
                );
                assert_eq!(s.reachability_info(), None);
                {
                    let _guard = db.parallel_lock.lock().unwrap();
                    assert_eq!(s.prepare_reachability_with_workers(32, w), Err(Error::Busy));
                }
                s.prepare_reachability_with_workers(32, w)
            })
            .unwrap();
            let actual = db.reachability.get().unwrap();
            assert_eq!(actual.count(), expected.count());
            for i in 0..193 {
                assert_eq!(
                    actual.contains(i),
                    expected.contains(i),
                    "record {i} workers {w}"
                );
            }
        }
        assert!(!expected.contains(64));
        assert!(!expected.contains(128));
        raw[182 + 65 * 47 + 4..182 + 65 * 47 + 6].copy_from_slice(&1u16.to_be_bytes());
        std::fs::write(&p, raw).unwrap();
        let bad = Database::open(&p, limits).unwrap();
        bad.read(&cancel, |s| {
            let expected = s.prepare_reachability(32);
            assert!(expected.is_err());
            assert_eq!(s.reachability_info(), None);
            assert_eq!(s.prepare_reachability_with_workers(32, 4), expected);
            assert_eq!(s.reachability_info(), None);
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn parallel_count_preserves_errors_and_cancellation() {
        let tmp = Temp(std::env::temp_dir().join(format!(
            "scidvault-parallel-error-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        let g = game();
        let cancel = Cancel::default();
        crate::codec::logical_writer::create4(&tmp.0, [Ok(&g), Ok(&g), Ok(&g)], &cancel).unwrap();
        let p = tmp.0.join("database.si4");
        let limits = source::Limits {
            index_bytes: 1 << 20,
            name_bytes: 1 << 20,
        };
        let q = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(BoardAtom::Exact(ExactPosition::from_board(
                    &gigachess::Board::startpos(),
                ))),
                Window::new(
                    1,
                    u16::MAX,
                    1,
                    MoveNumbering::Relative,
                    VariationScope::Mainline,
                )
                .unwrap(),
            )
            .unwrap(),
        )));
        let mut raw = std::fs::read(&p).unwrap();
        // First body truncation and later invalid offset are distinct
        // failures; ordered joining must return the earlier serial error.
        raw[182 + 4..182 + 6].copy_from_slice(&1u16.to_be_bytes());
        raw[182 + 47..182 + 47 + 4].copy_from_slice(&u32::MAX.to_be_bytes());
        std::fs::write(&p, raw).unwrap();
        let db = Database::open(&p, limits).unwrap();
        db.read(&cancel, |s| {
            let expected = s.query_count(&q);
            assert!(expected.is_err());
            for w in [2, 4, 8] {
                assert_eq!(s.query_count_parallel(&q, w), expected);
            }
            cancel.cancel();
            assert_eq!(s.query_count_parallel(&q, 4), Err(Error::Cancelled));
            Ok(())
        })
        .unwrap();
    }
    fn game() -> PlayableRecord {
        let line = Line {
            initial_comments: vec!["root".into()],
            moves: vec![Node {
                word: gigachess::Move::quiet(
                    gigachess::Square::new(12),
                    gigachess::Square::new(28),
                )
                .word(),
                annotation: Annotation {
                    before: vec![],
                    after: vec!["main".into()],
                    nags: vec![1],
                },
                alternatives: vec![Line {
                    initial_comments: vec!["alt root".into()],
                    moves: vec![Node {
                        word: gigachess::Move::quiet(
                            gigachess::Square::new(11),
                            gigachess::Square::new(27),
                        )
                        .word(),
                        annotation: Annotation {
                            before: vec![],
                            after: vec!["alt move".into()],
                            nags: vec![2],
                        },
                        alternatives: vec![],
                    }],
                }],
            }],
        };
        let game = Game {
            header: Header {
                id: GameId(99),
                white: Entity {
                    id: None,
                    name: Some("Alpha".into()),
                },
                black: Entity {
                    id: None,
                    name: Some("Beta".into()),
                },
                event: Entity::default(),
                site: Entity::default(),
                date: PartialDate {
                    year: 2000,
                    month: Some(2),
                    day: Some(29),
                },
                white_elo: Fact::Value(2400),
                black_elo: Fact::Missing,
                result: Fact::Value(Score::Draw),
                eco: Some("B20".into()),
                round: None,
                tags: Default::default(),
                mainline_plies: 1,
            },
            start: Start::Standard,
            line,
        };
        PlayableRecord {
            attributes: RecordAttributes::authored(&game).unwrap(),
            game,
        }
    }
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn canonical_supplemental_text_survives_two_native_roundtrips() {
        use chessdb::metadata::MetadataView;
        let tmp = Temp(std::env::temp_dir().join(format!(
            "scid-text-facts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        std::fs::create_dir(&tmp.0).unwrap();
        let mut typed = game();
        typed.attributes.source = Some("Public review fixture".into());
        typed.attributes.annotator = Some("Example annotator".into());
        typed
            .game
            .header
            .tags
            .insert("UnknownTag".into(), "keep".into());
        let mut raw = game();
        raw.game
            .header
            .tags
            .insert("sOuRcE".into(), "Legacy".into());
        raw.game.header.tags.insert("ANNOTATOR".into(), "".into());
        let mut absent = game();
        absent.attributes.source = Some("".into());
        absent.game.header.tags.insert("Sourcz".into(), "".into());
        let mut invalid = game();
        invalid.attributes.source = Some("badx".into());
        let cancel = Cancel::default();
        let dest = tmp.0.join("first");
        crate::codec::logical_writer::create4(
            &dest,
            [&typed, &raw, &absent, &invalid].into_iter().map(Ok),
            &cancel,
        )
        .unwrap();
        let sg = dest.join("database.sg4");
        let mut bytes = std::fs::read(&sg).unwrap();
        let at = bytes.windows(4).position(|b| b == b"badx").unwrap();
        bytes[at + 3] = 0xff;
        let at = bytes
            .windows(13)
            .position(|b| b == b"Source\x06Legacy")
            .unwrap();
        bytes[at..at + 6].copy_from_slice(b"sOuRcE");
        let at = bytes.windows(7).position(|b| b == b"Sourcz\x00").unwrap();
        bytes[at + 5] = b'e';
        std::fs::write(&sg, bytes).unwrap();
        let limits = source::Limits {
            index_bytes: 1 << 20,
            name_bytes: 1 << 20,
        };
        let db = Database::open(&dest.join("database.si4"), limits).unwrap();
        db.read(&cancel, |s| {
            let mut scratch = Scratch::default();
            let mut records = Vec::new();
            for (id, source, annotator) in [
                (
                    0,
                    Fact::Value("Public review fixture"),
                    Fact::Value("Example annotator"),
                ),
                (1, Fact::Value("Legacy"), Fact::Missing),
                (2, Fact::Missing, Fact::Missing),
                (3, Fact::Undecodable, Fact::Missing),
            ] {
                let r = s.read_record(GameId(id), &mut scratch)?.record;
                chessdb_conformance::check_owned_supplemental_text(&r, source, annotator).unwrap();
                // The reference metadata engine observes the same typed facts.
                // Header-only native queries still reject unsupported fields.
                struct OwnedCaps;
                impl query::Capabilities for OwnedCaps {
                    fn field(&self, _: chessdb::metadata::Field) -> bool {
                        true
                    }
                    fn eligibility(&self, _: query::Eligibility) -> bool {
                        true
                    }
                    fn sort(&self, _: query::Sort) -> bool {
                        true
                    }
                    fn projection(&self, _: query::Projection) -> bool {
                        true
                    }
                    fn record_atom(&self, a: &RecordAtom) -> bool {
                        matches!(a, RecordAtom::Metadata(_))
                    }
                }
                for (field, expected) in [
                    (TextField::Source, source),
                    (TextField::Annotator, annotator),
                ] {
                    use chessdb::{metadata::Field, query::Truth};
                    let f = Field::Text(field);
                    let text = Expr::atom(RecordAtom::Metadata(query::MetadataAtom::Text {
                        field,
                        mode: chessdb::text::TextMatch::Exact,
                        value: match expected {
                            Fact::Value(v) => v.into(),
                            _ => "nonempty".into(),
                        },
                    }));
                    let presence =
                        Expr::atom(RecordAtom::Metadata(query::MetadataAtom::Present(f)));
                    let absence = Expr::atom(RecordAtom::Metadata(query::MetadataAtom::Missing(f)));
                    let mut buf = String::new();
                    for (expr, truth) in [
                        (
                            text.clone(),
                            match expected {
                                Fact::Value(_) => Truth::Yes,
                                _ => Truth::Unknown,
                            },
                        ),
                        (
                            text.negate(),
                            match expected {
                                Fact::Value(_) => Truth::No,
                                _ => Truth::Unknown,
                            },
                        ),
                        (presence, Truth::known(matches!(expected, Fact::Value(_)))),
                        (absence, Truth::known(matches!(expected, Fact::Missing))),
                    ] {
                        let q = Query::new(expr);
                        let plan =
                            chessdb_exec::query::CompiledMetadata::new(&q, &OwnedCaps).unwrap();
                        let actual = plan.evaluate(&r, &mut buf);
                        if expected == Fact::Undecodable {
                            assert!(matches!(actual, Err(query::QueryError::Undecodable(_))));
                        } else {
                            assert_eq!(actual, Ok(truth));
                        }
                        assert!(s.query_count(&q).is_err());
                    }
                }
                assert!(!r.game.header.tags.keys().any(
                    |k| k.eq_ignore_ascii_case("source") || k.eq_ignore_ascii_case("annotator")
                ));
                if id == 0 {
                    assert_eq!(r.game.header.tags["UnknownTag"], "keep");
                }
                if id == 3 {
                    assert!(
                        r.attributes
                            .additional
                            .as_ref()
                            .unwrap()
                            .details
                            .as_ref()
                            .unwrap()
                            .provenance
                            .iter()
                            .any(|p| p.bytes() == b"bad\xff")
                    );
                }
                records.push(r);
            }
            let policy = crate::codec::logical_writer::LossPolicy {
                source_evidence: true,
                reported_count: false,
            };
            let second = tmp.0.join("second");
            crate::codec::logical_writer::create4_with_policy(
                &second,
                records[..3].iter().map(Ok),
                &cancel,
                policy,
            )?;
            let copy = Database::open(&second.join("database.si4"), limits)?;
            copy.read(&cancel, |cs| {
                for (i, expected) in records[..3].iter().enumerate() {
                    let r = cs.read_record(GameId(i as u64), &mut scratch)?.record;
                    chessdb_conformance::check_owned_supplemental_text(
                        &r,
                        expected.text(TextField::Source),
                        expected.text(TextField::Annotator),
                    )
                    .unwrap();
                    assert_eq!(r.game.header.tags, expected.game.header.tags);
                }
                Ok(())
            })?;
            assert!(
                crate::codec::logical_writer::create4_with_policy(
                    &tmp.0.join("invalid"),
                    [Ok(&records[3])],
                    &cancel,
                    policy
                )
                .is_err()
            );
            Ok(())
        })
        .unwrap();
        typed
            .game
            .header
            .tags
            .insert("source".into(), "conflict".into());
        assert!(
            crate::codec::logical_writer::create4(&tmp.0.join("conflict"), [Ok(&typed)], &cancel)
                .is_err()
        );
        raw.game
            .header
            .tags
            .insert("Source".into(), "duplicate".into());
        assert!(
            crate::codec::logical_writer::create4(&tmp.0.join("duplicate"), [Ok(&raw)], &cancel)
                .is_err()
        );
    }

    #[test]
    fn explicit_legacy_encoding_applies_to_reads_and_queries() {
        let tmp = Temp(std::env::temp_dir().join(format!(
            "scidvault-encoding-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        let mut g = game();
        g.game.header.white.name = Some("Jxrg".into());
        g.game.line.initial_comments = vec!["cafx".into()];
        g.game.header.tags.insert("Source".into(), "price x".into());
        let cancel = Cancel::default();
        crate::codec::logical_writer::create4(&tmp.0, [Ok(&g)], &cancel).unwrap();
        let replace = |suffix: &str, old: &[u8], new: &[u8]| {
            let p = tmp.0.join(format!("database.{suffix}"));
            let mut bytes = std::fs::read(&p).unwrap();
            assert_eq!(old.len(), new.len());
            let at = bytes.windows(old.len()).position(|w| w == old).unwrap();
            bytes[at..at + old.len()].copy_from_slice(new);
            std::fs::write(p, bytes).unwrap();
        };
        replace("sn4", b"Jxrg", b"J\xf6rg");
        replace("sg4", b"cafx", b"caf\xe9");
        replace("sg4", b"price x", b"price \x80");
        let p = tmp.0.join("database.si4");
        let limits = source::Limits {
            index_bytes: 1 << 20,
            name_bytes: 1 << 20,
        };
        let strict = Database::open(&p, limits).unwrap();
        assert!(
            strict
                .read(&cancel, |s| s
                    .read_record(GameId(0), &mut Scratch::default()))
                .is_err()
        );
        for (enc, expected) in [
            (crate::codec::TextEncoding::Latin1, "price \u{80}"),
            (crate::codec::TextEncoding::Windows1252, "price €"),
        ] {
            let db = Database::open_encoded(&p, limits, enc).unwrap();
            db.read(&cancel, |s| {
                let r = s.read_record(GameId(0), &mut Scratch::default())?;
                assert_eq!(r.record.game.header.white.name.as_deref(), Some("Jörg"));
                assert_eq!(r.record.game.line.initial_comments, ["café"]);
                assert_eq!(r.record.attributes.source.as_deref(), Some(expected));
                assert!(!r.record.game.header.tags.contains_key("Source"));
                let name = |field| {
                    Expr::atom(RecordAtom::Metadata(query::MetadataAtom::Text {
                        field,
                        mode: chessdb::text::TextMatch::Exact,
                        value: "Jörg".into(),
                    }))
                };
                let q = Query::new(name(TextField::White).or(name(TextField::Black)));
                let page = s.page(&q, &PageRequest::new(10)?, Cancellation::default())?;
                assert_eq!(page.ids, [GameId(0)]);
                s.prepare_postings(1 << 20)?;
                assert_eq!(
                    s.page(&q, &PageRequest::new(10)?, Cancellation::default())?,
                    page
                );
                let q = Query::new(Expr::atom(RecordAtom::Annotation(
                    annotation::Predicate::new(
                        annotation::Scope::Initial,
                        annotation::Criterion::Text {
                            value: "café".into(),
                            mode: chessdb::text::TextMatch::Contains,
                        },
                    ),
                )));
                assert_eq!(s.query_count(&q)?, 1);
                Ok(())
            })
            .unwrap();
        }
        assert!(
            crate::codec::TextEncoding::Windows1252
                .decode(&[0x81])
                .is_none()
        );
        assert_eq!(
            crate::codec::TextEncoding::Latin1
                .decode(&[0xc3, 0xa9])
                .unwrap(),
            "Ã©"
        );
        assert_eq!(
            crate::codec::TextEncoding::Utf8
                .decode(&[0xc3, 0xa9])
                .unwrap(),
            "é"
        );
    }
    #[test]
    fn scoped_driver_uses_canonical_contracts() {
        let tmp = Temp(std::env::temp_dir().join(format!(
            "scidvault-driver-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        let g = game();
        let cancel = Cancel::default();
        crate::codec::logical_writer::create4(&tmp.0, [Ok(&g), Ok(&g), Ok(&g)], &cancel).unwrap();
        let p = tmp.0.join("database.si4");
        let mut raw = std::fs::read(&p).unwrap();
        raw[182 + 47 + 8] |= 8;
        std::fs::write(&p, raw).unwrap();
        let limits = source::Limits {
            index_bytes: 1 << 20,
            name_bytes: 1 << 20,
        };
        let db = Database::open(&p, limits).unwrap();
        let page = db
            .read(&cancel, |s| {
                assert_eq!(s.consistency(), Consistency::ImmutableByContract);
                let p = s.browse(Eligibility::Games, &PageRequest::new(1)?)?;
                assert_eq!(p.ids, [GameId(0)]);
                assert!(p.next.is_some());
                assert_eq!(p.exact_total, None);
                assert_eq!(
                    s.browse(Eligibility::Games, &PageRequest::count_only())?
                        .exact_total,
                    Some(2)
                );
                assert_eq!(
                    s.browse_selected(
                        Eligibility::Games,
                        StateSelection::MarkedDeleted,
                        &PageRequest::new(10)?
                    )?
                    .ids,
                    [GameId(1)]
                );
                let mut scratch = Scratch::default();
                let r = s.read_record(GameId(0), &mut scratch)?;
                let mut expected = g.game.clone();
                expected.header.id = GameId(0);
                assert_eq!(r.record.game, expected);
                let extra = r.record.attributes.additional.as_ref().unwrap();
                assert!(
                    extra
                        .details
                        .as_ref()
                        .unwrap()
                        .ratings
                        .iter()
                        .all(|r| r.values().is_empty())
                );
                assert_eq!(
                    chessdb::metadata::MetadataView::rating(
                        &r.record,
                        chessdb::metadata::PlayerSide::White,
                        chessdb::metadata::RatingKind::ELO
                    ),
                    Fact::Value(2400)
                );
                for side in [
                    chessdb::metadata::PlayerSide::White,
                    chessdb::metadata::PlayerSide::Black,
                ] {
                    for kind in chessdb::metadata::RatingKind::all() {
                        use chessdb::metadata::MetadataView;
                        let native = HeaderView::new(s.header(GameId(0))?, s.source.names());
                        assert_eq!(r.record.rating(side, kind), native.rating(side, kind));
                    }
                }
                // Native-to-native logical export without stripping attributes
                // or cloning the move tree. The destination receives a new ID;
                // source provenance loss is explicitly authorized and counted.
                let dest = tmp.0.join("logical-copy");
                let policy = crate::codec::logical_writer::LossPolicy {
                    source_evidence: true,
                    reported_count: false,
                };
                let report = crate::codec::logical_writer::create4_with_policy(
                    &dest,
                    [Ok(&r.record)],
                    &cancel,
                    policy,
                )?;
                assert_eq!(report.records, 1);
                assert_eq!(report.source_evidence_records, 1);
                assert_eq!(report.reported_count_records, 0);
                let copy = Database::open(&dest.join("database.si4"), limits)?;
                copy.read(&cancel, |cs| {
                    let result = cs.read_record(GameId(0), &mut Scratch::default())?;
                    assert_eq!(result.record.game, expected);
                    assert_eq!(
                        result.record.attributes.additional,
                        r.record.attributes.additional
                    );
                    Ok(())
                })?;
                assert_eq!(
                    r.coverage.summary().inventory(),
                    annotation::Inventory::NativeSource
                );
                assert_eq!(
                    r.record
                        .attributes
                        .provenance
                        .as_ref()
                        .unwrap()
                        .source_record(),
                    Some(GameId(0))
                );
                assert_eq!(s.read_record(GameId(1), &mut scratch), Err(Error::NotFound));
                assert_eq!(
                    s.read_selected(GameId(1), &mut scratch)?.state,
                    RecordState::MarkedDeleted
                );
                let b = gigachess::fen::parse_fen(
                    "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
                )
                .unwrap();
                let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                    Expr::atom(BoardAtom::Exact(ExactPosition::from_board(&b))),
                    Window::new(
                        1,
                        100,
                        1,
                        MoveNumbering::Relative,
                        VariationScope::AllVariations,
                    )?,
                )?)));
                assert_eq!(
                    s.page(&q, &PageRequest::new(10)?, Cancellation::default())?
                        .ids,
                    [GameId(0), GameId(2)]
                );
                let witnesses = s
                    .record_witnesses(
                        GameId(0),
                        &q.clone().with_projection(Projection::AllWitnesses),
                        Cancellation::default(),
                    )?
                    .unwrap();
                assert_eq!(witnesses.len(), 1);
                assert_eq!(witnesses[0].variation, [0, 0]);
                assert_eq!(witnesses[0].ply, 1);
                let name = |field| {
                    Expr::atom(RecordAtom::Metadata(query::MetadataAtom::Text {
                        field,
                        mode: chessdb::text::TextMatch::Exact,
                        value: "alpha".into(),
                    }))
                };
                let q = Query::new(name(TextField::White).or(name(TextField::Black)));
                let before = s.page(&q, &PageRequest::new(10)?, Cancellation::default())?;
                assert_eq!(s.prepare_postings(0), Err(Error::ResourceLimit));
                assert_eq!(s.accelerator_bytes(), 0);
                {
                    let _guard = db.prepare_lock.lock().unwrap();
                    assert_eq!(s.prepare_postings(1 << 20), Err(Error::Busy));
                    assert_eq!(
                        s.page(&q, &PageRequest::new(10)?, Cancellation::default())?,
                        before
                    );
                }
                s.prepare_postings(1 << 20)?;
                assert_eq!(
                    s.page(&q, &PageRequest::new(10)?, Cancellation::default())?,
                    before
                );
                struct Visitor(Vec<GameId>);
                impl header::Visitor for Visitor {
                    type Error = Error;
                    fn header<V: chessdb::metadata::MetadataView>(
                        &mut self,
                        id: GameId,
                        v: header::Projection<'_, V>,
                    ) -> Result<()> {
                        assert!(matches!(
                            v.get(Field::Text(TextField::White)),
                            Some(header::Value::Text(Fact::Value("Alpha")))
                        ));
                        self.0.push(id);
                        Ok(())
                    }
                }
                let start = ExactPosition::from_board(&gigachess::Board::startpos());
                let q = Query::new(Expr::True);
                let stats = s.opening_statistics(&q, &start)?;
                let other = Database::open(&tmp.0.join("database.si4"), limits)?;
                let filtered = Query::new(name(TextField::White).or(name(TextField::Black)));
                let expected = other.read(&cancel, |o| o.opening_statistics(&filtered, &start))?;
                let actual = s.opening_statistics(&filtered, &start)?;
                assert_eq!(actual.continuations, expected.continuations);
                assert_eq!(actual.total, expected.total);
                assert_eq!(s.opening_count(&filtered, &start)?, expected.total);
                let one = PageRequest::new(1)?.with_total();
                let a = other.read(&cancel, |o| o.opening_rows(&filtered, &start, &one))?;
                let filtered_rows = s.opening_rows(&filtered, &start, &one)?;
                assert_eq!(a.rows, filtered_rows.rows);
                assert_eq!(a.page.exact_total, filtered_rows.page.exact_total);
                let b2 = s.opening_rows(
                    &filtered,
                    &start,
                    &PageRequest::new(1)?.after(filtered_rows.page.next.unwrap()),
                )?;
                assert_eq!(b2.rows[0].id, GameId(2));

                let exact = |position: ExactPosition| -> Result<Query> {
                    Ok(Query::new(Expr::atom(RecordAtom::Exists(
                        PositionSearch::new(
                            Expr::atom(BoardAtom::Exact(position)),
                            Window::new(
                                1,
                                u16::MAX,
                                1,
                                MoveNumbering::Relative,
                                VariationScope::Mainline,
                            )?,
                        )?,
                    ))))
                };
                let initial_query = exact(start.clone())?;
                for workers in [1, 2, 4, 8] {
                    assert_eq!(s.query_count_parallel(&initial_query, workers)?, 2);
                }
                assert!(matches!(
                    s.query_count_parallel(&initial_query, 0),
                    Err(Error::Invalid(_))
                ));
                assert!(matches!(
                    s.query_count_parallel(&initial_query, 9),
                    Err(Error::Invalid(_))
                ));
                {
                    let _guard = db.parallel_lock.lock().unwrap();
                    assert_eq!(s.query_count_parallel(&initial_query, 2), Err(Error::Busy));
                }

                let before = s.page(
                    &initial_query,
                    &PageRequest::new(10)?.with_total(),
                    Cancellation::default(),
                )?;
                let reference_plan = search::compile_reference(&initial_query)?;
                let mut reference = search::Executor::shared(&reference_plan);
                let mut reader = s.source.sequential(1 << 20).map_err(source_error)?;
                let mut expected_ids = Vec::new();
                for i in 0..s.source.len() {
                    let h = s.source.header(i).ok_or(Error::NotFound)?;
                    if native_membership(
                        i,
                        h,
                        s.source.names(),
                        &mut reader,
                        &mut reference,
                        Cancellation::default(),
                    )? {
                        expected_ids.push(GameId(i as u64));
                    }
                }
                assert_eq!(before.ids, expected_ids);
                assert_eq!(before.exact_total, Some(expected_ids.len() as u64));
                let before_opening =
                    s.opening_rows(&q, &start, &PageRequest::new(10)?.with_total())?;
                assert_eq!(s.prepare_reachability(0), Err(Error::ResourceLimit));
                assert_eq!(s.reachability_info(), None);
                {
                    let _guard = db.reachability_lock.lock().unwrap();
                    assert_eq!(s.prepare_reachability(8), Err(Error::Busy));
                }
                s.prepare_reachability(8)?;
                assert_eq!(s.reachability_info(), Some((2, 8)));
                assert_eq!(s.query_count_parallel(&initial_query, 4)?, 2);
                assert_eq!(
                    s.page(
                        &initial_query,
                        &PageRequest::new(10)?.with_total(),
                        Cancellation::default()
                    )?,
                    before
                );
                assert_eq!(
                    s.opening_rows(&q, &start, &PageRequest::new(10)?.with_total())?,
                    before_opening
                );
                assert_eq!(s.opening_statistics(&q, &start)?, stats);
                let absent = ExactPosition::from_board(&b);
                assert_eq!(s.query_count(&exact(absent.clone())?)?, 0);
                assert_eq!(s.opening_count(&q, &absent)?, 0);
                assert_eq!(stats.total, 2);
                let m = Some(
                    gigachess::Move::quiet(gigachess::Square::new(12), gigachess::Square::new(28))
                        .word(),
                );
                assert_eq!(stats.continuations[&m].draws, 2);
                assert_eq!(stats.continuations[&m].rating_sum, [4800, 0]);
                assert_eq!(s.opening_count(&q, &start)?, 2);
                let first = s.opening_rows(&q, &start, &PageRequest::new(1)?)?;
                assert_eq!(first.rows[0].ply, 0);
                assert_eq!(first.rows[0].next, m);
                let resumed = s.opening_rows(
                    &q,
                    &start,
                    &PageRequest::new(1)?.after(first.page.next.unwrap()),
                )?;
                assert_eq!(resumed.rows[0].id, GameId(2));
                assert!(resumed.page.next.is_none());
                let mut ids = Vec::new();
                let c = s
                    .stream_records(Eligibility::Games, |r| {
                        ids.push(r.record.game.header.id);
                        Ok::<(), Error>(())
                    })
                    .map_err(|e| match e {
                        VisitError::Driver(e) | VisitError::Request(e) | VisitError::Visitor(e) => {
                            e
                        }
                    })?;
                assert_eq!(ids, [GameId(0), GameId(2)]);
                assert_eq!(c.active.games, 2);
                assert_eq!(c.marked_deleted.games, 1);
                assert_eq!(c.selected, 2);
                let mut visitor = Visitor(vec![]);
                s.visit_headers(
                    header::Request::indexed(
                        &[GameId(2), GameId(0), GameId(2)],
                        &[Field::Text(TextField::White)],
                    ),
                    &mut visitor,
                )
                .map_err(|e| match e {
                    VisitError::Driver(e) | VisitError::Request(e) | VisitError::Visitor(e) => e,
                })?;
                assert_eq!(visitor.0, [GameId(2), GameId(0), GameId(2)]);
                // Visitor failures remain distinct from source errors, and
                // an invalid request is rejected before any delivery.
                struct Reject(usize);
                impl header::Visitor for Reject {
                    type Error = &'static str;
                    fn header<V: chessdb::metadata::MetadataView>(
                        &mut self,
                        _: GameId,
                        _: header::Projection<'_, V>,
                    ) -> std::result::Result<(), Self::Error> {
                        self.0 += 1;
                        Err("caller stopped")
                    }
                }
                let mut reject = Reject(0);
                assert!(matches!(
                    s.visit_headers(
                        header::Request::indexed(
                            &[GameId(0), GameId(2)],
                            &[Field::Text(TextField::White)]
                        ),
                        &mut reject
                    ),
                    Err(VisitError::Visitor("caller stopped"))
                ));
                assert_eq!(reject.0, 1);
                assert!(matches!(
                    s.visit_headers(
                        header::Request::indexed(
                            &[GameId(0)],
                            &[Field::Number(chessdb::metadata::NumberField::MainlinePlies)]
                        ),
                        &mut reject
                    ),
                    Err(VisitError::Request(Error::Unsupported(_)))
                ));
                assert_eq!(reject.0, 1);
                let mut delivered = 0;
                assert!(matches!(
                    s.stream_records(Eligibility::Games, |_| {
                        delivered += 1;
                        Err("destination refused")
                    }),
                    Err(VisitError::Visitor("destination refused"))
                ));
                assert_eq!(delivered, 1);

                Ok(p)
            })
            .unwrap();
        let request = PageRequest::new(1).unwrap().after(page.next.unwrap());
        assert_eq!(
            db.read(&cancel, |s| s.browse(Eligibility::Games, &request))
                .unwrap()
                .ids,
            [GameId(2)]
        );
        let bytes = db.read(&cancel, |s| Ok(s.accelerator_bytes())).unwrap();
        assert!(bytes > 0);
        db.read(&cancel, |s| {
            assert_eq!(s.accelerator_bytes(), bytes);
            assert_eq!(s.prepare_postings(0), Err(Error::ResourceLimit));
            s.prepare_postings(1 << 20)?;
            let name = |field| {
                Expr::atom(RecordAtom::Metadata(query::MetadataAtom::Text {
                    field,
                    mode: chessdb::text::TextMatch::Exact,
                    value: "alpha".into(),
                }))
            };
            let q = Query::new(name(TextField::White).or(name(TextField::Black)));
            assert_eq!(
                s.page(&q, &PageRequest::new(10)?, Cancellation::default())?
                    .ids,
                [GameId(0), GameId(2)]
            );
            Ok(())
        })
        .unwrap();
        assert_eq!(
            db.read(&cancel, |s| Ok(s.reachability_info())).unwrap(),
            Some((2, 8))
        );
        let reopened = Database::open(&p, limits).unwrap();
        assert_eq!(
            reopened
                .read(&cancel, |s| Ok(s.reachability_info()))
                .unwrap(),
            None
        );
        assert_eq!(
            reopened
                .read(&cancel, |s| Ok(s.accelerator_bytes()))
                .unwrap(),
            0
        );
        assert_eq!(
            reopened.read(&cancel, |s| s.browse(Eligibility::Games, &request)),
            Err(Error::StaleCursor)
        );
        cancel.cancel();
        assert_eq!(db.read(&cancel, |_| Ok(())), Err(Error::Cancelled));
    }
}
