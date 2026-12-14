//! Internal SI5 realization of the same canonical ChessDB session contracts.
//! No public format activation or unsupported query/search profile is implied.
use crate::{
    codec,
    driver::{SessionCaps, new_snapshot, ordered_page, selection, source_error},
    logical_reader,
    metadata_projection::HeaderView5,
    search, source5,
};
use chessdb::{
    GameId,
    header::{self, HeaderReader},
    lifecycle::{
        self, LifecycleRead, RecordIdentity, RecordIdentityInspection, RecordState, StateSelection,
    },
    metadata::Field,
    profile::{Profile, SupportedProfile},
    query::{
        self, Cancellation, Capabilities, Eligibility, Page, PageRequest, Query, QueryError,
        QueryPages, QueryWitnesses, RecordKind, Snapshot, Sort, Witness,
    },
    read::{
        Consistency, Database as DatabaseContract, DriverDescriptor, OpeningCount, OpeningRows,
        OpeningStatistics, ReadRecord, RecordBrowse, RecordCatalogue, RecordRead, RecordStream,
        SearchCount, Session as SessionContract, VisitError,
    },
    record::{Cancel, Error},
};
use std::{
    num::NonZeroUsize,
    path::Path,
    sync::{Mutex, OnceLock, TryLockError},
};

type Result<T> = std::result::Result<T, Error>;

pub(crate) struct Database5 {
    source: source5::Source,
    snapshot: Snapshot,
    reachability: OnceLock<codec::reachability::Certified>,
    reachability_lock: Mutex<()>,
    parallel_lock: Mutex<()>,
    material: OnceLock<codec::reachability::Certified>,
    material_lock: Mutex<()>,
}

impl Database5 {
    pub fn open(
        path: &Path,
        limits: source5::Limits,
        encoding: codec::TextEncoding,
        cancel: &Cancel,
    ) -> Result<Self> {
        cancel.check()?;
        let source =
            source5::Source::open(path, limits, encoding, Some(&|| cancel.check().is_err()))
                .map_err(source_error)?;
        cancel.check()?;
        Ok(Self {
            source,
            snapshot: new_snapshot()?,
            reachability: OnceLock::new(),
            reachability_lock: Mutex::new(()),
            parallel_lock: Mutex::new(()),
            material: OnceLock::new(),
            material_lock: Mutex::new(()),
        })
    }
}

pub(crate) struct Session5<'a> {
    source: &'a source5::Session<'a>,
    snapshot: Snapshot,
    cancel: &'a Cancel,
    reachability: &'a OnceLock<codec::reachability::Certified>,
    reachability_lock: &'a Mutex<()>,
    parallel_lock: &'a Mutex<()>,
    material: &'a OnceLock<codec::reachability::Certified>,
    material_lock: &'a Mutex<()>,
}

#[derive(Default)]
pub(crate) struct Scratch5 {
    raw: source5::Scratch,
    projection: logical_reader::Scratch,
}

impl DatabaseContract for Database5 {
    type Error = Error;
    type Session<'a> = Session5<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&Self::Session<'_>) -> Result<T>,
    ) -> Result<T> {
        cancel.check()?;
        // Like the legacy family, allow callbacks to explicitly handle
        // cancellation. Individual operations check their scoped token.
        self.source
            .read(None, |native| {
                Ok(operation(&Session5 {
                    source: native,
                    snapshot: self.snapshot,
                    cancel,
                    reachability: &self.reachability,
                    reachability_lock: &self.reachability_lock,
                    parallel_lock: &self.parallel_lock,
                    material: &self.material,
                    material_lock: &self.material_lock,
                }))
            })
            .map_err(source_error)?
    }
}

const PROFILES: [SupportedProfile; 12] = [
    SupportedProfile::experimental(Profile::RecordBrowse),
    SupportedProfile::experimental(Profile::RecordRead),
    SupportedProfile::experimental(Profile::HeaderProjection),
    SupportedProfile::experimental(Profile::LifecycleRead),
    SupportedProfile::experimental(Profile::RecordStream),
    SupportedProfile::experimental(Profile::QueryPages),
    SupportedProfile::experimental(Profile::QueryCount),
    SupportedProfile::experimental(Profile::QueryWitnesses),
    SupportedProfile::experimental(Profile::OpeningStatistics),
    SupportedProfile::experimental(Profile::OpeningRows),
    SupportedProfile::experimental(Profile::OpeningCount),
    SupportedProfile::experimental(Profile::PreparedOpeningExplorer),
];

/// Conservative count envelope only, with unknown geometry represented by
/// all possible squares and no always-occupied square. Only callers holding
/// the separate material certificate may use this native terminal field.
fn material_bounds(raw: u32) -> chessdb_exec::material::MaterialBounds {
    let mut min = [0i16; 12];
    for (i, shift) in [12, 0].into_iter().enumerate() {
        let side = raw >> shift;
        min[i * 6..i * 6 + 6].copy_from_slice(&[
            (side & 15) as i16,
            ((side >> 4) & 3) as i16,
            ((side >> 6) & 3) as i16,
            ((side >> 8) & 3) as i16,
            ((side >> 10) & 3) as i16,
            1,
        ]);
    }
    chessdb_exec::material::MaterialBounds {
        min,
        max: [8, 2, 2, 2, 1, 1, 8, 2, 2, 2, 1, 1],
        ever: [u64::MAX; 12],
        always: [0; 12],
    }
}
/// Single dictionary-text leaf. Cache results lazily, never observe an
/// unused invalid name or a deleted record. Shared Unicode fold/Needle
/// semantics; missing is Unknown and therefore selects neither polarity.
struct NameSelection {
    slot: usize,
    kind: usize,
    needle: chessdb::text::Needle,
    negated: bool,
    memo: Vec<u8>,
    folded: String,
}
impl NameSelection {
    fn compile(query: &Query, names: &codec::si5::Names<'_>) -> Result<Option<Self>> {
        use chessdb::{
            metadata::TextField,
            query::{Expr, MetadataAtom, Projection, RecordAtom},
        };
        if query.projection() != Projection::Ids {
            return Ok(None);
        }
        let (expr, negated) = match query.expression() {
            Expr::Not(inner) => (inner.as_ref(), true),
            expr => (expr, false),
        };
        let Expr::Atom(RecordAtom::Metadata(MetadataAtom::Text { field, value, mode })) = expr
        else {
            return Ok(None);
        };
        let (slot, kind) = match field {
            TextField::White => (0, 0),
            TextField::Black => (1, 0),
            TextField::Event => (2, 1),
            TextField::Site => (3, 2),
            TextField::Round => (4, 3),
            _ => return Ok(None),
        };
        let Some(needle) = chessdb::text::Needle::new(value, *mode) else {
            return Ok(None);
        };
        let count = names.count(kind);
        // Bounded optional acceleration; large dictionaries use the same
        // direct canonical evaluation without retained per-ID storage.
        let mut memo = Vec::new();
        if count <= 1 << 20 && memo.try_reserve_exact(count).is_ok() {
            memo.resize(count, 0);
        }
        Ok(Some(Self {
            slot,
            kind,
            needle,
            negated,
            memo,
            folded: String::new(),
        }))
    }
    fn matches(
        &mut self,
        row: codec::si5::RowView<'_>,
        names: &codec::si5::Names<'_>,
        encoding: codec::TextEncoding,
    ) -> Result<bool> {
        if row.flags() & 8 != 0 {
            return Ok(false);
        }
        let id = row.ids()[self.slot];
        if let Some(&v) = self.memo.get(id as usize)
            && v != 0
        {
            return Ok(v == 2);
        }
        let raw = names
            .get(self.kind, id)
            .ok_or(QueryError::Undecodable("metadata field"))?;
        let yes = if raw.is_empty() || raw == b"?" {
            false
        } else {
            let text = encoding
                .decode(raw)
                .ok_or(QueryError::Undecodable("metadata field"))?;
            self.folded.clear();
            chessdb::text::fold_into(&text, &mut self.folded);
            self.needle.matches_folded(&self.folded) != self.negated
        };
        if let Some(v) = self.memo.get_mut(id as usize) {
            *v = if yes { 2 } else { 1 };
        }
        Ok(yes)
    }
}
impl Session5<'_> {
    /// Explicit, bounded certificate preparation. Both certificate types
    /// share the same admission, ordered validation and atomic publication.
    pub fn prepare_reachability(&self, max_bytes: usize) -> Result<()> {
        self.prepare_reachability_with_workers(max_bytes, 1)
    }
    pub fn prepare_reachability_with_workers(
        &self,
        max_bytes: usize,
        workers: usize,
    ) -> Result<()> {
        self.prepare_certificate::<false>(max_bytes, workers)
    }
    pub fn reachability_info(&self) -> Option<(usize, usize)> {
        self.reachability.get().map(|b| (b.count(), b.bytes()))
    }
    pub fn prepare_material(&self, max_bytes: usize) -> Result<()> {
        self.prepare_material_with_workers(max_bytes, 1)
    }
    pub fn prepare_material_with_workers(&self, max_bytes: usize, workers: usize) -> Result<()> {
        self.prepare_certificate::<true>(max_bytes, workers)
    }
    pub fn material_info(&self) -> Option<(usize, usize)> {
        self.material.get().map(|b| (b.count(), b.bytes()))
    }
    fn prepare_certificate<const MATERIAL: bool>(
        &self,
        max_bytes: usize,
        workers: usize,
    ) -> Result<()> {
        self.cancel.check()?;
        if !(1..=8).contains(&workers) {
            return Err(Error::Invalid("parallel worker count must be 1..8".into()));
        }
        let (published, lock) = if MATERIAL {
            (self.material, self.material_lock)
        } else {
            (self.reachability, self.reachability_lock)
        };
        let fits = |bits: &codec::reachability::Certified| {
            if bits.bytes() <= max_bytes {
                Ok(())
            } else {
                Err(Error::ResourceLimit)
            }
        };
        if let Some(bits) = published.get() {
            return fits(bits);
        }
        let _guard = lock.try_lock().map_err(|e| match e {
            TryLockError::WouldBlock => Error::Busy,
            TryLockError::Poisoned(_) => Error::Internal("certificate preparation lock".into()),
        })?;
        if let Some(bits) = published.get() {
            return fits(bits);
        }
        let mut bits = codec::reachability::Certified::new(self.source.len(), max_bytes)
            .map_err(|e| source_error(e.into()))?;
        let fill = |start_word: usize, words: &mut [u64]| -> Result<()> {
            let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
            let mut scratch = codec::Scratch::default();
            let stop = || self.cancel.check().is_err();
            for (j, word) in words.iter_mut().enumerate() {
                let start = (start_word + j) * 64;
                for i in start..(start + 64).min(self.source.len()) {
                    self.cancel.check()?;
                    let row = self.source.row(i).ok_or(Error::NotFound)?;
                    if row.flags() & 8 != 0 {
                        continue;
                    }
                    let body = reader.record_bytes(i).map_err(source_error)?;
                    let valid = if MATERIAL {
                        codec::reachability::verify_material_signature5(
                            row,
                            body,
                            &mut scratch,
                            Some(&stop),
                        )
                    } else {
                        codec::reachability::verify_signature_variant::<true>(
                            row,
                            body,
                            row.chess960(),
                            &mut scratch,
                            Some(&stop),
                        )
                    }
                    .map_err(|e| source_error(e.into()))?;
                    if valid {
                        *word |= 1u64 << (i % 64);
                    }
                }
            }
            self.cancel.check()?;
            Ok(())
        };
        if workers == 1 || self.source.len() <= 64 {
            fill(0, bits.words_mut())?;
        } else {
            let _parallel = self.parallel_lock.try_lock().map_err(|e| match e {
                TryLockError::WouldBlock => Error::Busy,
                TryLockError::Poisoned(_) => Error::Internal("parallel admission lock".into()),
            })?;
            let words = bits.words_mut();
            let chunk = words.len().div_ceil(workers);
            let fill = &fill;
            std::thread::scope(|scope| -> Result<()> {
                let mut handles = Vec::new();
                handles
                    .try_reserve_exact(workers)
                    .map_err(|_| Error::ResourceLimit)?;
                let mut spawn_error = None;
                for (part, words) in words.chunks_mut(chunk).enumerate() {
                    match std::thread::Builder::new()
                        .stack_size(2 << 20)
                        .spawn_scoped(scope, move || fill(part * chunk, words))
                    {
                        Ok(handle) => handles.push(handle),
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
                            "parallel certificate worker panicked".into(),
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
        }
        bits.recount();
        self.cancel.check()?;
        published
            .set(bits)
            .map_err(|_| Error::Internal("certificate already initialized".into()))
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
        if !plan.needs_body()
            || self.reachability.get().is_some() && plan.exact_target().is_some()
            || self.material.get().is_some()
                && matches!(query.expression(), query::Expr::Atom(query::RecordAtom::Exists(p)) if matches!(&p.expression,query::Expr::Atom(query::BoardAtom::Material(_))))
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
                            count += u64::from(self.native_membership(
                                i,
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
    fn native_membership(
        &self,
        i: usize,
        reader: &mut source5::Sequential<'_, '_>,
        executor: &mut search::Executor<'_>,
        cancel: Cancellation<'_>,
    ) -> Result<bool> {
        let id = GameId(i as u64);
        let view = self.header(id)?;
        let mut error = None;
        let result = executor.evaluate5(
            id,
            &view,
            self.source.encoding(),
            || {
                reader.record_bytes(i).map_err(|e| {
                    error = Some(e);
                    QueryError::Backend("SCID5 body read")
                })
            },
            cancel,
        );
        if let Some(e) = error {
            return Err(source_error(e));
        }
        Ok(result?.0)
    }
    fn slot(&self, id: GameId) -> Result<usize> {
        let i = usize::try_from(id.0).map_err(|_| Error::NotFound)?;
        if i >= self.source.len() {
            return Err(Error::NotFound);
        }
        Ok(i)
    }

    fn header(&self, id: GameId) -> Result<HeaderView5<'_>> {
        let row = self.source.row(self.slot(id)?).ok_or(Error::NotFound)?;
        Ok(HeaderView5::indexed5(
            row,
            self.source.names(),
            self.source.encoding(),
        ))
    }

    fn state(&self, id: GameId) -> Result<RecordState> {
        let row = self.source.row(self.slot(id)?).ok_or(Error::NotFound)?;
        Ok(if row.flags() & 8 == 0 {
            RecordState::Active
        } else {
            RecordState::MarkedDeleted
        })
    }

    fn read_any(
        &self,
        id: GameId,
        scratch: &mut Scratch5,
    ) -> Result<ReadRecord<logical_reader::Coverage>> {
        self.cancel.check()?;
        let state = self.state(id)?;
        let native = self
            .source
            .record_input(self.slot(id)?, &mut scratch.raw)
            .map_err(source_error)?;
        let (record, coverage) = logical_reader::project5(
            id,
            self.snapshot,
            native.row_view(),
            native.names(),
            native.encoding(),
            native.body(),
            &mut scratch.projection,
            self.cancel,
        )?;
        self.cancel.check()?;
        Ok(ReadRecord {
            record,
            coverage,
            state,
        })
    }
}

impl SessionContract for Session5<'_> {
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
impl RecordBrowse for Session5<'_> {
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
impl RecordRead for Session5<'_> {
    type Scratch = Scratch5;
    type Coverage = logical_reader::Coverage;
    fn read_record(
        &self,
        id: GameId,
        scratch: &mut Scratch5,
    ) -> Result<ReadRecord<Self::Coverage>> {
        self.cancel.check()?;
        if self.state(id)? != RecordState::Active {
            return Err(Error::NotFound);
        }
        self.read_any(id, scratch)
    }
}
impl HeaderReader for Session5<'_> {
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
            let h = self.header(id).map_err(VisitError::Driver)?;
            visitor
                .header(id, header::Projection::new(request.fields, &h))
                .map_err(VisitError::Visitor)?;
        }
        self.cancel.check().map_err(VisitError::Driver)
    }
}
impl RecordIdentityInspection for Session5<'_> {
    fn record_identity(&self, id: GameId) -> Result<RecordIdentity> {
        self.cancel.check()?;
        Ok(RecordIdentity {
            id,
            kind: Some(RecordKind::Game),
            state: self.state(id)?,
        })
    }
}
impl LifecycleRead for Session5<'_> {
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
        ordered_page(
            self.snapshot,
            &query,
            request,
            self.source.len(),
            Cancellation(Some(&stopped)),
            |i| Ok(state.accepts(self.state(GameId(i as u64))?)),
            |i, sort| Ok(sort.key(GameId(i as u64), &self.header(GameId(i as u64))?)?),
        )
    }
    fn read_selected(
        &self,
        id: GameId,
        scratch: &mut Scratch5,
    ) -> Result<ReadRecord<Self::Coverage>> {
        self.read_any(id, scratch)
    }
}
impl Session5<'_> {
    #[inline(never)]
    fn date_page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
        date: search::DateSelection,
    ) -> Result<Page> {
        ordered_page(
            self.snapshot,
            query,
            request,
            self.source.len(),
            cancel,
            |i| Ok(date.evaluate(self.source.row(i).ok_or(Error::NotFound)?)?),
            |i, sort| Ok(sort.key(GameId(i as u64), &self.header(GameId(i as u64))?)?),
        )
    }
    #[inline(never)]
    fn elo_page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
        elo: search::EloSelection,
    ) -> Result<Page> {
        ordered_page(
            self.snapshot,
            query,
            request,
            self.source.len(),
            cancel,
            |i| Ok(elo.evaluate(self.source.row(i).ok_or(Error::NotFound)?)?),
            |i, sort| Ok(sort.key(GameId(i as u64), &self.header(GameId(i as u64))?)?),
        )
    }
    #[inline(never)]
    fn dictionary_page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Page>> {
        let Some(mut names) = NameSelection::compile(query, self.source.names())? else {
            return Ok(None);
        };
        ordered_page(
            self.snapshot,
            query,
            request,
            self.source.len(),
            cancel,
            |i| {
                names.matches(
                    self.source.row(i).ok_or(Error::NotFound)?,
                    self.source.names(),
                    self.source.encoding(),
                )
            },
            |i, sort| Ok(sort.key(GameId(i as u64), &self.header(GameId(i as u64))?)?),
        )
        .map(Some)
    }
}
impl QueryPages for Session5<'_> {
    fn capabilities(&self) -> impl Capabilities + '_ {
        SessionCaps { witnesses: false }
    }
    fn page(&self, query: &Query, request: &PageRequest, cancel: Cancellation<'_>) -> Result<Page> {
        let stop = || self.cancel.check().is_err() || cancel.check().is_err();
        let cancel = Cancellation(Some(&stop));
        cancel.check()?;
        query::validate_capabilities(query, &self.capabilities())?;
        if let Some(date) = search::DateSelection::compile_validated(query)? {
            return self.date_page(query, request, cancel, date);
        }
        if let Some(elo) = search::EloSelection::compile_validated(query) {
            return self.elo_page(query, request, cancel, elo);
        }
        if let Some(result) = self.dictionary_page(query, request, cancel)? {
            return Ok(result);
        }
        let plan = search::compile(query)?;
        let mut executor = search::Executor::new(&plan);
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        // Like the legacy family, do not construct a probe on an
        // unprepared handle. Option::zip would evaluate it eagerly.
        #[allow(clippy::manual_option_zip)]
        let certified = self
            .reachability
            .get()
            .and_then(|bits| plan.exact_probe().map(|probe| (bits, probe)));
        let material = if let Some(bits) = self.material.get()
            && query.projection() == query::Projection::Ids
            && let query::Expr::Atom(query::RecordAtom::Exists(p)) = query.expression()
            && p.window.scope() == query::VariationScope::Mainline
            && let query::Expr::Atom(query::BoardAtom::Material(m)) = &p.expression
        {
            Some((bits, chessdb_exec::material::Material::new(m)?))
        } else {
            None
        };
        let mut prefix = codec::Scratch::default();
        ordered_page(
            self.snapshot,
            query,
            request,
            self.source.len(),
            cancel,
            |i| {
                if let Some((bits, probe)) = certified {
                    let view = self.header(GameId(i as u64))?;
                    if let Some(yes) = bits.membership(i, view.row(), probe) {
                        return Ok(yes);
                    }
                    if bits.contains(i) {
                        let target = plan
                            .exact_target()
                            .ok_or_else(|| Error::Internal("certified exact plan".into()))?;
                        let body = reader.record_bytes(i).map_err(source_error)?;
                        return Ok(search::native_exact_certified_variant::<true>(
                            body,
                            view.row().chess960(),
                            target,
                            &mut prefix,
                            cancel,
                        )?);
                    }
                }
                if let Some((bits, m)) = &material
                    && bits.contains(i)
                {
                    let row = self.source.row(i).ok_or(Error::NotFound)?;
                    if !m.may_match_bounds(&material_bounds(row.material())) {
                        return Ok(false);
                    }
                }
                self.native_membership(i, &mut reader, &mut executor, cancel)
            },
            |i, sort| Ok(sort.key(GameId(i as u64), &self.header(GameId(i as u64))?)?),
        )
    }
}
impl Session5<'_> {
    // Direct packed-date count using branch-minimal table-driven `evaluate_ymd`.
    // Intentionally omits the E15 one-entry memo so alternating and diverse
    // real-world date distributions gain the same direct-scan speedup without
    // branch-misprediction regressions. Deleted rows never evaluate date bits.
    fn direct_date_count(&self, date: search::DateSelection) -> Result<u64> {
        // Choose the native field once, not on every row. Both arms keep
        // the same canonical date validation, missing and negation logic.
        if date.is_event() {
            self.direct_date_field_count::<true>(date)
        } else {
            self.direct_date_field_count::<false>(date)
        }
    }
    #[inline(never)]
    fn direct_date_field_count<const EVENT: bool>(
        &self,
        date: search::DateSelection,
    ) -> Result<u64> {
        self.cancel.check()?;
        let mut total = 0u64;
        for i in 0..self.source.len() {
            if i & 255 == 0 {
                self.cancel.check()?;
            }
            let row = self.source.row(i).ok_or(Error::NotFound)?;
            if row.flags() & 8 != 0 {
                continue;
            }
            total += u64::from(date.evaluate_packed(row.packed_date::<EVENT>())?);
        }
        self.cancel.check()?;
        Ok(total)
    }
}
impl Session5<'_> {
    // Count-only execution needs neither page keys nor page construction.
    // Retain the same ordered row evaluation and per-row cancellation as
    // ordered_page; the caller has already validated the query/boundary.
    #[inline(never)]
    fn direct_metadata_count(
        &self,
        mut selected: impl FnMut(codec::si5::RowView<'_>) -> Result<bool>,
    ) -> Result<u64> {
        let mut total = 0u64;
        for i in 0..self.source.len() {
            self.cancel.check()?;
            let row = self.source.row(i).ok_or(Error::NotFound)?;
            total += u64::from(selected(row)?);
        }
        self.cancel.check()?;
        Ok(total)
    }
}
impl SearchCount for Session5<'_> {
    fn query_count(&self, query: &Query) -> Result<u64> {
        use chessdb::metadata::TextField;
        let selection = query.clone().with_sort(Sort::Id);
        let expression = match selection.expression() {
            query::Expr::Not(inner) => inner.as_ref(),
            expr => expr,
        };
        if selection.projection() == query::Projection::Ids
            && matches!(
                expression,
                query::Expr::Atom(query::RecordAtom::Metadata(
                    query::MetadataAtom::Date(_) | query::MetadataAtom::EventDate(_)
                ))
            )
        {
            self.cancel.check()?;
            query::validate_capabilities(&selection, &self.capabilities())?;
            let date = search::DateSelection::compile_validated(&selection)?
                .ok_or_else(|| Error::Internal("SCID date count plan".into()))?;
            PageRequest::count_only().validated_boundary(self.snapshot, &selection, None)?;
            return self.direct_date_count(date);
        }
        if let Some(elo) = search::EloSelection::compile_validated(&selection) {
            self.cancel.check()?;
            query::validate_capabilities(&selection, &self.capabilities())?;
            PageRequest::count_only().validated_boundary(self.snapshot, &selection, None)?;
            return self.direct_metadata_count(|row| Ok(elo.evaluate(row)?));
        }
        if selection.projection() == query::Projection::Ids
            && matches!(
                expression,
                query::Expr::Atom(query::RecordAtom::Metadata(query::MetadataAtom::Text {
                    field: TextField::White
                        | TextField::Black
                        | TextField::Event
                        | TextField::Site
                        | TextField::Round,
                    ..
                }))
            )
        {
            self.cancel.check()?;
            query::validate_capabilities(&selection, &self.capabilities())?;
            if let Some(mut names) = NameSelection::compile(&selection, self.source.names())? {
                PageRequest::count_only().validated_boundary(self.snapshot, &selection, None)?;
                return self.direct_metadata_count(|row| {
                    names.matches(row, self.source.names(), self.source.encoding())
                });
            }
        }
        self.page(
            &selection,
            &PageRequest::count_only(),
            Cancellation::default(),
        )?
        .exact_total
        .ok_or(Error::Internal("SCID count".into()))
    }
}
impl QueryWitnesses for Session5<'_> {
    fn witness_capabilities(&self) -> impl Capabilities + '_ {
        SessionCaps { witnesses: true }
    }
    fn record_witnesses(
        &self,
        id: GameId,
        query: &Query,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Vec<Witness>>> {
        let stop = || self.cancel.check().is_err() || cancel.check().is_err();
        let cancel = Cancellation(Some(&stop));
        cancel.check()?;
        query::validate_capabilities(query, &self.witness_capabilities())?;
        let i = self.slot(id)?;
        let view = self.header(id)?;
        let plan = search::compile_reference(query)?;
        let mut executor = search::Executor::shared(&plan);
        let mut scratch = source5::Scratch::default();
        let mut error = None;
        let result = executor.evaluate5(
            id,
            &view,
            self.source.encoding(),
            || {
                self.source.record_bytes(i, &mut scratch).map_err(|e| {
                    error = Some(e);
                    QueryError::Backend("SCID5 body read")
                })
            },
            cancel,
        );
        if let Some(e) = error {
            return Err(source_error(e));
        }
        let (yes, witnesses) = result?;
        cancel.check()?;
        Ok(yes.then(|| witnesses.to_vec()))
    }
}

impl Session5<'_> {
    fn visit_opening(
        &self,
        query: &Query,
        target: &query::ExactPosition,
        start: usize,
        mut visit: impl FnMut(query::ExplorerRow, HeaderView5<'_>) -> Result<bool>,
    ) -> Result<()> {
        let stopped = || self.cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        cancel.check()?;
        let certified = self
            .reachability
            .get()
            .map(|bits| (bits, codec::reachability::Probe::new(target)));
        let selection = crate::opening::Selection::new5(query)?;
        let mut text = String::new();
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        let mut scratch = codec::Scratch::default();
        for i in start..self.source.len() {
            cancel.check()?;
            let id = GameId(i as u64);
            let header = self.header(id)?;
            if !selection.accepts5(&header, &mut text)? {
                continue;
            }
            if certified.is_some_and(|(bits, probe)| bits.excludes(i, header.row(), probe)) {
                continue;
            }
            let body = reader.record_bytes(i).map_err(source_error)?;
            let row = if certified.is_some_and(|(bits, _)| bits.contains(i)) {
                crate::opening::first_certified5(
                    id,
                    body,
                    header.row().chess960(),
                    target,
                    &mut scratch,
                    cancel,
                )?
            } else {
                crate::opening::first5(
                    id,
                    body,
                    header.row().chess960(),
                    target,
                    &mut scratch,
                    cancel,
                )?
            };
            if let Some(row) = row
                && !visit(row, header)?
            {
                break;
            }
        }
        cancel.check()?;
        Ok(())
    }
}
impl OpeningStatistics for Session5<'_> {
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
impl Session5<'_> {
    #[inline(never)]
    fn membership_opening_count<const CONTINUATION_POLL: bool>(
        &self,
        target: &query::ExactPosition,
        mut selected: impl FnMut(codec::si5::RowView<'_>) -> Result<bool>,
    ) -> Result<u64> {
        let stopped = || self.cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        cancel.check()?;
        let certified = self
            .reachability
            .get()
            .map(|bits| (bits, codec::reachability::Probe::new(target)));
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        let mut scratch = codec::Scratch::default();
        let mut total = 0u64;
        for i in 0..self.source.len() {
            cancel.check()?;
            let row = self.source.row(i).ok_or(Error::NotFound)?;
            if !selected(row)? {
                continue;
            }
            if certified.is_some_and(|(bits, probe)| bits.excludes(i, row, probe)) {
                continue;
            }
            let body = reader.record_bytes(i).map_err(source_error)?;
            let certified = certified.is_some_and(|(bits, _)| bits.contains(i));
            let found = if CONTINUATION_POLL {
                crate::opening::contains_with_continuation_poll5(
                    body,
                    row.chess960(),
                    target,
                    &mut scratch,
                    cancel,
                    certified,
                )?
            } else {
                crate::opening::contains5(
                    body,
                    row.chess960(),
                    target,
                    &mut scratch,
                    cancel,
                    certified,
                )?
            };
            if found {
                total = total.checked_add(1).ok_or(Error::ResourceLimit)?;
            }
        }
        cancel.check()?;
        Ok(total)
    }
}
impl OpeningCount for Session5<'_> {
    fn opening_count(&self, query: &Query, target: &query::ExactPosition) -> Result<u64> {
        let selection = query.clone().with_sort(Sort::Id);
        // Date-only selection can reject rows without constructing a
        // name/metadata view; matching rows keep the existing checked replay.
        if let Some(date) = search::DateSelection::compile_validated(&selection)? {
            query::validate_capabilities(&selection, &search::MainlineCaps)?;
            return self.membership_opening_count::<false>(target, |row| Ok(date.evaluate(row)?));
        }
        // A total does not consume the first continuation or ExplorerRow.
        // Only the unrestricted IDs selection uses this new lane; all other
        // selection shapes keep the established visitor and its semantics.
        if selection.projection() == query::Projection::Ids
            && matches!(selection.expression(), query::Expr::True)
        {
            self.cancel.check()?;
            crate::opening::Selection::new5(&selection)?;
            return self.membership_opening_count::<true>(target, |row| Ok(row.flags() & 8 == 0));
        }
        let mut total = 0u64;
        self.visit_opening(&selection, target, 0, |_, _| {
            total = total.checked_add(1).ok_or(Error::ResourceLimit)?;
            Ok(true)
        })?;
        Ok(total)
    }
}
impl chessdb::read::PreparedOpeningExplorer for Session5<'_> {
    type Prepared = crate::opening::PreparedOpening;
    fn prepare_opening(
        &self,
        query: &Query,
        target: &query::ExactPosition,
        limits: chessdb::read::OpeningPreparationLimits,
    ) -> Result<Self::Prepared> {
        self.cancel.check()?;
        let mut builder = chessdb_exec::query::PreparedOpeningRowsBuilder::new(
            self.snapshot,
            query,
            target,
            limits,
        )?;
        let selection = builder.selection().clone();
        crate::opening::Selection::new5(&selection)?;
        self.visit_opening(&selection, target, 0, |row, _| {
            builder.push(row)?;
            Ok(true)
        })?;
        self.cancel.check()?;
        Ok(crate::opening::PreparedOpening(builder.finish()))
    }
    fn prepared_opening_count(&self, prepared: &Self::Prepared) -> Result<u64> {
        let stopped = || self.cancel.check().is_err();
        Ok(prepared
            .0
            .count(self.snapshot, Cancellation(Some(&stopped)))?)
    }
    fn prepared_opening_statistics(
        &self,
        prepared: &Self::Prepared,
    ) -> Result<query::OpeningStatistics> {
        let stopped = || self.cancel.check().is_err();
        Ok(prepared.0.statistics(
            self.snapshot,
            &search::MainlineCaps,
            Cancellation(Some(&stopped)),
            |id, stats| {
                let h = self
                    .header(id)
                    .map_err(|_| QueryError::Undecodable("prepared SCID5 header"))?;
                stats.observe(&h)
            },
        )?)
    }
    fn prepared_opening_rows(
        &self,
        prepared: &Self::Prepared,
        query: &Query,
        target: &query::ExactPosition,
        request: &PageRequest,
    ) -> Result<query::OpeningRows> {
        let stopped = || self.cancel.check().is_err();
        Ok(prepared.0.rows(
            self.snapshot,
            query,
            target,
            request,
            &search::MainlineCaps,
            Cancellation(Some(&stopped)),
            |id, sort| {
                let h = self
                    .header(id)
                    .map_err(|_| QueryError::Undecodable("prepared SCID5 header"))?;
                sort.key(id, &h)
            },
        )?)
    }
}
impl OpeningRows for Session5<'_> {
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
impl RecordStream for Session5<'_> {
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
            let state = self.state(id).map_err(VisitError::Driver)?;
            catalogue
                .observe_state(Some(RecordKind::Game), state)
                .map_err(VisitError::Driver)?;
            if state != RecordState::Active {
                continue;
            }
            let native = reader
                .record_input(i)
                .map_err(source_error)
                .map_err(VisitError::Driver)?;
            let (record, coverage) = logical_reader::project5(
                id,
                self.snapshot,
                native.row_view(),
                native.names(),
                native.encoding(),
                native.body(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::{
        metadata::{Fact, MetadataView, NumberField, PlayerSide, RatingKind, TextField},
        read::ProjectionCoverage,
    };
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    struct Temp(PathBuf);
    impl Temp {
        fn fixture() -> (Self, PathBuf) {
            let dir = std::env::temp_dir().join(format!(
                "scidvault-contract5-{}-{}",
                std::process::id(),
                NEXT_TEMP.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir(&dir).unwrap();
            let temp = Self(dir);
            let original = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
            let path = temp.0.join("records.si5");
            let data = fs::read(&original).unwrap();
            let index = codec::si5::Index::parse(&data).unwrap();
            let mut rows = Vec::new();
            for i in 0..3 {
                let mut row = index.view(i).unwrap().decode();
                if i == 1 {
                    row.flags |= 8;
                }
                rows.extend_from_slice(&row.encode().unwrap());
            }
            fs::write(&path, rows).unwrap();
            for ext in ["sn5", "sg5"] {
                fs::copy(original.with_extension(ext), path.with_extension(ext)).unwrap();
            }
            (temp, path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn open(path: &Path, cancel: &Cancel) -> Result<Database5> {
        Database5::open(
            path,
            source5::Limits::default(),
            codec::TextEncoding::Utf8,
            cancel,
        )
    }

    struct Visitor {
        ids: Vec<GameId>,
        fail_after: Option<usize>,
    }
    impl header::Visitor for Visitor {
        type Error = &'static str;
        fn header<V: MetadataView>(
            &mut self,
            id: GameId,
            view: header::Projection<'_, V>,
        ) -> std::result::Result<(), Self::Error> {
            assert!(matches!(
                view.get(Field::Text(TextField::White)),
                Some(header::Value::Text(Fact::Value(_)))
            ));
            self.ids.push(id);
            if self.fail_after == Some(self.ids.len()) {
                Err("visitor failure")
            } else {
                Ok(())
            }
        }
    }

    // Room 2 independently authored synthetic records. Expectations derive
    // from chess positions and known move sequences, not another SCID reader.
    fn phase2_authored_fixture(bodies: &[(&[u8], u16)]) -> (Temp, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "scidvault-phase2-authored-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&dir).unwrap();
        let temp = Temp(dir);
        let path = temp.0.join("records.si5");
        let mut index = Vec::new();
        let mut game = Vec::new();
        for &(body, plies) in bodies {
            let row = codec::si5::Row {
                offset: game.len() as u64,
                length: body.len() as u32,
                plies,
                ..Default::default()
            };
            index.extend_from_slice(&row.encode().unwrap());
            game.extend_from_slice(body);
        }
        fs::write(&path, index).unwrap();
        fs::write(path.with_extension("sg5"), game).unwrap();
        fs::write(path.with_extension("sn5"), b"\x08P\x09E\x0aS\x0bR").unwrap();
        (temp, path)
    }

    fn phase2_custom_body(fen: &str, moves: &[u8]) -> Vec<u8> {
        let mut body = vec![0, 1];
        body.extend_from_slice(fen.as_bytes());
        body.push(0);
        body.extend_from_slice(moves);
        body.push(15);
        body
    }

    #[test]
    fn phase2_long_occurrence_preserves_full_ply_identity() {
        use chessdb::{
            MoveNumbering,
            query::{
                BoardAtom, ExactPosition, Expr, PositionSearch, Projection, RecordAtom,
                VariationScope, Window,
            },
        };
        // Alternating null moves leave placement unchanged; the first e4
        // occurs at ply 66001, beyond u16::MAX. The packed ply count is
        // deliberately modulo 1024, not authoritative occurrence identity.
        const NULLS: usize = 66_000;
        let mut body = vec![0; NULLS + 2];
        body.extend([0xcf, 15]);
        let (_temp, path) = phase2_authored_fixture(&[(&body, ((NULLS + 1) % 1024) as u16)]);
        let target = ExactPosition::from_board(
            &gigachess::fen::parse_fen(
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
            )
            .unwrap(),
        );
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            for numbering in [MoveNumbering::Relative, MoveNumbering::Fen] {
                let query = Query::new(Expr::atom(RecordAtom::Exists(
                    PositionSearch::new(
                        Expr::atom(BoardAtom::Exact(target.clone())),
                        Window::new(33_001, 33_001, 1, numbering, VariationScope::Mainline)
                            .unwrap(),
                    )
                    .unwrap(),
                )))
                .with_projection(Projection::AllWitnesses);
                let found = s
                    .record_witnesses(GameId(0), &query, Cancellation::default())?
                    .unwrap();
                assert_eq!(found.len(), 1);
                assert_eq!(found[0].game, GameId(0));
                assert_eq!(found[0].ply, 66_001);
                assert_eq!(found[0].start_ply, 66_001);
                assert!(found[0].variation.is_empty());
                assert_eq!(found[0].next, None);
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_exact_position_distinguishes_rights_and_effective_ep() {
        use chessdb::{
            MoveNumbering,
            query::{
                BoardAtom, ExactPosition, Expr, PositionSearch, Projection, RecordAtom,
                VariationScope, Window,
            },
        };
        // Equal piece placement is intentionally insufficient. The final
        // pair has a pinned e5 pawn, so d6 is not a legally capturable EP square.
        let fens = [
            "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1",
            "4k3/8/8/8/8/8/8/R3K2R w - - 0 1",
            "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
            "4k3/8/8/3pP3/8/8/8/4K3 w - - 0 2",
            "k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
            "k3r3/8/8/3pP3/8/8/8/4K3 w - - 0 2",
            "4k3/8/8/8/8/8/8/R3K2R b - - 0 1",
        ];
        let bodies: Vec<_> = fens
            .iter()
            .map(|fen| phase2_custom_body(fen, &[]))
            .collect();
        let entries: Vec<_> = bodies.iter().map(|body| (body.as_slice(), 0)).collect();
        let (_temp, path) = phase2_authored_fixture(&entries);
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            for (i, fen) in fens.iter().enumerate() {
                let expected: &[u64] = match i {
                    0 => &[0],
                    1 => &[1],
                    2 => &[2],
                    3 => &[3],
                    4 | 5 => &[4, 5],
                    6 => &[6],
                    _ => unreachable!(),
                };
                let target = ExactPosition::from_board(&gigachess::fen::parse_fen(fen).unwrap());
                let query = Query::new(Expr::atom(RecordAtom::Exists(
                    PositionSearch::new(
                        Expr::atom(BoardAtom::Exact(target)),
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
                assert_eq!(s.query_count(&query)?, expected.len() as u64);
                let witness_query = query.with_projection(Projection::AllWitnesses);
                for id in 0..fens.len() as u64 {
                    let found =
                        s.record_witnesses(GameId(id), &witness_query, Cancellation::default())?;
                    assert_eq!(
                        found.is_some(),
                        expected.contains(&id),
                        "target {i}, record {id}"
                    );
                    if let Some(found) = found {
                        assert_eq!(found.len(), 1);
                        assert_eq!(found[0].game, GameId(id));
                        assert_eq!(found[0].ply, 0);
                        assert_eq!(found[0].start_ply, 0);
                        assert!(found[0].variation.is_empty());
                        assert_eq!(found[0].next, None);
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_bishop_colour_after_underpromotion_and_capture() {
        use chessdb::{
            MoveNumbering,
            material::MaterialCondition,
            query::{
                BoardAtom, Expr, PositionSearch, Projection, RecordAtom, VariationScope, Window,
            },
        };
        // a8=B+ Kxa8. White briefly has an a8 bishop opposite to the g7
        // black bishop; neither the initial nor the final board qualifies.
        let body = phase2_custom_body("8/Pk4b1/8/8/8/8/8/7K w - - 0 1", &[0x1a, 0x06]);
        let (_temp, path) = phase2_authored_fixture(&[(&body, 2)]);
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let material = MaterialCondition {
                opposite_bishops: true,
                ..Default::default()
            };
            let query = Query::new(Expr::atom(RecordAtom::Exists(
                PositionSearch::new(
                    Expr::atom(BoardAtom::Material(material)),
                    Window::new(1, 10, 1, MoveNumbering::Relative, VariationScope::Mainline)
                        .unwrap(),
                )
                .unwrap(),
            )));
            for prepared in [false, true] {
                if prepared {
                    s.prepare_material(8)?;
                    s.prepare_reachability(8)?;
                }
                assert_eq!(s.query_count(&query)?, 1);
                let found = s
                    .record_witnesses(
                        GameId(0),
                        &query.clone().with_projection(Projection::AllWitnesses),
                        Cancellation::default(),
                    )?
                    .unwrap();
                assert_eq!(found.len(), 1);
                assert_eq!(found[0].ply, 1);
                assert_eq!(found[0].start_ply, 1);
                assert!(found[0].variation.is_empty());
                assert_eq!(
                    found[0].next,
                    Some(
                        gigachess::Move::quiet(
                            gigachess::Square::from_alg("b7").unwrap(),
                            gigachess::Square::from_alg("a8").unwrap(),
                        )
                        .word()
                    )
                );
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_reported_annotation_estimates_are_not_owned_counts() {
        use chessdb::read::CoverageSummary;
        // Native packed counters are deliberately inconsistent with the
        // physically present two comments and three NAG items.
        let body = [
            0, 0, 12, 0xcf, 11, 3, 11, 3, 11, 1, 12, 0xcf, 15, b'r', 0, b'm', 0,
        ];
        let (_temp, path) = phase2_authored_fixture(&[(&body, 2)]);
        let row = codec::si5::Row {
            length: body.len() as u32,
            plies: 2,
            counts: [15, 15, 15],
            ..Default::default()
        };
        fs::write(&path, row.encode().unwrap()).unwrap();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let header = s.header(GameId(0))?;
            assert_eq!(header.row().counts(), [15, 15, 15]);
            assert_eq!(header.number(NumberField::MainlinePlies), Fact::Unsupported);
            let result = s.read_record(GameId(0), &mut Scratch5::default())?;
            assert_eq!(result.record.game.header.mainline_plies, 2);
            let line = &result.record.game.line;
            assert_eq!(line.initial_comments, ["r"]);
            assert_eq!(line.moves[0].annotation.after, ["m"]);
            assert_eq!(line.moves[0].annotation.nags, [3, 3, 1]);
            assert_eq!(
                result.coverage.summary(),
                CoverageSummary::NativeSource {
                    observed: 5,
                    text: 2,
                    symbols: 3,
                    omitted: 0,
                    unresolved_attachments: 0,
                    relocated_text: 0,
                    language_labels_omitted: 0,
                    symbol_roles_omitted: 0,
                    decoding_fallback: 0,
                    metadata_incomplete: false,
                }
            );
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_pawn_masks_distinguish_equal_counts_and_doubled_files() {
        use chessdb::{
            MoveNumbering,
            query::{
                BoardAtom, Expr, PositionSearch, Projection, RecordAtom, VariationScope, Window,
            },
        };
        use gigachess::{Color, Role, Square};
        let bodies = [
            phase2_custom_body("4k3/8/8/8/P7/P7/8/4K3 w - - 0 1", &[]),
            phase2_custom_body("4k3/8/8/8/P7/1P6/8/4K3 w - - 0 1", &[]),
            phase2_custom_body("4k3/8/7p/7p/8/8/8/4K3 b - - 0 1", &[]),
        ];
        let entries: Vec<_> = bodies.iter().map(|body| (body.as_slice(), 0)).collect();
        let (_temp, path) = phase2_authored_fixture(&entries);
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        let bit = |name| 1u64 << Square::from_alg(name).unwrap().index();
        db.read(&cancel, |s| {
            let count = |color| {
                Expr::atom(BoardAtom::RoleCount {
                    color,
                    role: Role::Pawn,
                    min: 2,
                    max: 2,
                })
            };
            let mask = |color, squares| {
                Expr::atom(BoardAtom::PawnMask {
                    color,
                    mask: squares,
                })
            };
            let doubled = mask(Color::White, bit("a3") | bit("a4"));
            let split = mask(Color::White, bit("b3") | bit("a4"));
            let black = mask(Color::Black, bit("h5") | bit("h6"));
            for (expr, expected) in [
                (count(Color::White), vec![0, 1]),
                (doubled.clone(), vec![0]),
                (split.clone(), vec![1]),
                (black.clone(), vec![2]),
                (doubled.clone().or(black), vec![0, 2]),
                (count(Color::White).and(doubled.negate()), vec![1]),
                (count(Color::White).and(split.negate()), vec![0]),
            ] {
                let q = Query::new(Expr::atom(RecordAtom::Exists(
                    PositionSearch::new(
                        expr,
                        Window::new(1, 1, 1, MoveNumbering::Relative, VariationScope::Mainline)
                            .unwrap(),
                    )
                    .unwrap(),
                )));
                assert_eq!(s.query_count(&q)?, expected.len() as u64);
                let q = q.with_projection(Projection::AllWitnesses);
                for id in 0..3 {
                    let found = s.record_witnesses(GameId(id), &q, Cancellation::default())?;
                    assert_eq!(found.is_some(), expected.contains(&id));
                    if let Some(found) = found {
                        assert_eq!(found.len(), 1);
                        assert_eq!(found[0].ply, 0);
                        assert_eq!(found[0].start_ply, 0);
                        assert_eq!(found[0].next, None);
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_owned_rating_domain_preserves_every_fact() {
        use chessdb::metadata::{RatingCategory, RatingSystem};
        let body = [0, 0, 15];
        // Known native type mapping, independent of rating_kind().
        let kinds = [
            RatingKind::ELO,
            RatingKind {
                system: RatingSystem::Generic,
                category: RatingCategory::Unspecified,
            },
            RatingKind {
                system: RatingSystem::Generic,
                category: RatingCategory::Rapid,
            },
            RatingKind {
                system: RatingSystem::Iccf,
                category: RatingCategory::Unspecified,
            },
            RatingKind {
                system: RatingSystem::Uscf,
                category: RatingCategory::Unspecified,
            },
            RatingKind {
                system: RatingSystem::Dwz,
                category: RatingCategory::Unspecified,
            },
            RatingKind {
                system: RatingSystem::Ecf,
                category: RatingCategory::Unspecified,
            },
        ];
        let values = [0, 1, 2400, 4000, 4001, 4095];
        let cases: Vec<_> = (0..8u8)
            .flat_map(|code| values.into_iter().map(move |value| (code, value)))
            .collect();
        let entries = vec![(body.as_slice(), 0); cases.len()];
        let (_temp, path) = phase2_authored_fixture(&entries);
        let mut index = Vec::new();
        for (id, &(code, value)) in cases.iter().enumerate() {
            let row = codec::si5::Row {
                offset: (id * body.len()) as u64,
                length: body.len() as u32,
                ratings: [value, value],
                rating_types: [code, code],
                ..Default::default()
            };
            index.extend_from_slice(&row.encode().unwrap());
        }
        fs::write(&path, index).unwrap();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let mut scratch = Scratch5::default();
            for (id, &(code, value)) in cases.iter().enumerate() {
                let id = GameId(id as u64);
                let header = s.header(id)?;
                let owned = s.read_record(id, &mut scratch)?;
                for side in [PlayerSide::White, PlayerSide::Black] {
                    for kind in RatingKind::all() {
                        let expected = if !kinds.contains(&kind) {
                            Fact::Unsupported
                        } else if code > 6 || value > 4000 {
                            Fact::Undecodable
                        } else if value != 0 && kinds[usize::from(code)] == kind {
                            Fact::Value(u32::from(value))
                        } else {
                            Fact::Missing
                        };
                        assert_eq!(
                            header.rating(side, kind),
                            expected,
                            "{id:?} {side:?} {kind:?}"
                        );
                        assert_eq!(
                            owned.record.rating(side, kind),
                            expected,
                            "{id:?} {side:?} {kind:?}"
                        );
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_combined_pawn_material_mirror_persistence_on_branches() {
        use chessdb::{
            Fragment, Man, MoveNumbering,
            material::{Count, MaterialCondition},
            query::{
                BoardAtom, Expr, FragmentCondition, PositionSearch, Projection, RecordAtom,
                VariationScope, Window,
            },
        };
        use gigachess::{Color, Role, Square};
        // 0: e4 (d4 d5) e5 Nf3. 1: d4 d5 Nf3.
        // 2: e4 c5 Nf3 (excluded c5 ends the run). 3: empty.
        let branch = [0, 0, 0xcf, 13, 0xbf, 0xbf, 14, 0xcf, 0x67, 15];
        let reflected = [0, 0, 0xbf, 0xbf, 0x67, 15];
        let excluded = [0, 0, 0xcf, 0xaf, 0x67, 15];
        let empty = [0, 0, 15];
        let (_temp, path) =
            phase2_authored_fixture(&[(&branch, 3), (&reflected, 3), (&excluded, 3), (&empty, 0)]);
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        let man = |sq, color, role| {
            (
                Square::from_alg(sq).unwrap().index() as u8,
                Man::Piece(color, role),
            )
        };
        let mut fragment = FragmentCondition::new(Fragment {
            men: vec![man("e4", Color::White, Role::Pawn)],
        });
        fragment.alternatives = Fragment {
            men: vec![
                man("e5", Color::Black, Role::Pawn),
                man("g1", Color::White, Role::Knight),
            ],
        };
        fragment.exclude = Fragment {
            men: vec![man("c5", Color::Black, Role::Pawn)],
        };
        fragment.mirror_vertical = true;
        let mut material = MaterialCondition::default();
        material.white.pawns = Some(Count::exactly(8));
        material.black.pawns = Some(Count::exactly(8));
        let expr = Expr::atom(BoardAtom::Fragment(fragment))
            .and(Expr::atom(BoardAtom::Material(material)))
            .and(
                Expr::atom(BoardAtom::RoleCount {
                    color: Color::Black,
                    role: Role::Knight,
                    min: 0,
                    max: 1,
                })
                .negate(),
            );
        let nf3 = gigachess::Move::quiet(
            Square::from_alg("g1").unwrap(),
            Square::from_alg("f3").unwrap(),
        )
        .word();
        db.read(&cancel, |s| {
            for prepared in [false, true] {
                if prepared {
                    s.prepare_reachability(8)?;
                    s.prepare_material(8)?;
                }
                for numbering in [MoveNumbering::Relative, MoveNumbering::Fen] {
                    for scope in [VariationScope::Mainline, VariationScope::AllVariations] {
                        for (first, last, length, expected) in [
                            (1, 2, 2, 2u64),
                            (1, 1, 2, 2),
                            (2, 2, 2, 0),
                            (1, 2, 3, 2),
                            (1, 1, 3, 0),
                        ] {
                            let q =
                                Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                                    expr.clone(),
                                    Window::new(first, last, length, numbering, scope)?,
                                )?)));
                            let page = s.page(
                                &q,
                                &PageRequest::new(4)?.with_total(),
                                Cancellation::default(),
                            )?;
                            assert_eq!(page.exact_total, Some(expected));
                            assert_eq!(
                                page.ids,
                                if expected == 2 {
                                    vec![GameId(0), GameId(1)]
                                } else {
                                    vec![]
                                }
                            );
                            for workers in [1, 2, 4, 8] {
                                assert_eq!(s.query_count_parallel(&q, workers)?, expected);
                            }
                        }
                        let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                            expr.clone(),
                            Window::new(1, 2, 2, numbering, scope)?,
                        )?)))
                        .with_projection(Projection::AllWitnesses);
                        for id in 0..4u64 {
                            let actual =
                                s.record_witnesses(GameId(id), &q, Cancellation::default())?;
                            if id >= 2 {
                                assert!(actual.is_none());
                                continue;
                            }
                            let mut actual: Vec<_> = actual
                                .unwrap()
                                .into_iter()
                                .map(|w| {
                                    assert_eq!(w.game, GameId(id));
                                    (w.variation, w.ply, w.start_ply, w.next)
                                })
                                .collect();
                            let mut expected =
                                vec![(vec![], 2, 1, Some(nf3)), (vec![], 3, 1, None)];
                            if id == 0 && scope == VariationScope::AllVariations {
                                expected.push((vec![0, 0], 2, 1, None));
                            }
                            actual.sort();
                            expected.sort();
                            assert_eq!(actual, expected);
                        }
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn phase2_invalid_castling_and_missing_ep_victim_fail_closed() {
        // Independent known-negative chess positions. A raw castle
        // instruction is not authorization to cross an attacked square;
        // a diagonal pawn move is not legal EP without the victim.
        for (fen, opcode, chess960) in [
            ("4kr2/8/8/8/8/8/8/4K2R w K - 0 1", 10, false),
            ("4k3/8/8/8/8/8/8/4K2R w - - 0 1", 10, false),
            ("4k3/8/8/8/8/8/8/4K3 w K - 0 1", 10, false),
            ("4k1r1/8/8/8/8/8/8/4K1R1 w G - 0 1", 10, true),
            ("4k3/8/8/4P3/8/8/8/4K3 w - d6 0 1", 0x10, false),
        ] {
            let body = phase2_custom_body(fen, &[opcode, 15]);
            let mut scratch = codec::Scratch::default();
            let mut moves = 0;
            let result = codec::scan_variant_cancelable::<true>(
                &body,
                &mut scratch,
                chess960,
                None,
                |event| {
                    if matches!(event, codec::Event::Move { .. }) {
                        moves += 1;
                    }
                },
            );
            assert!(result.is_err(), "invalid replay accepted: {fen}");
            assert_eq!(moves, 0, "invalid move was emitted: {fen}");
            if !chess960 {
                assert!(
                    codec::scan_variant_cancelable::<false>(
                        &body,
                        &mut scratch,
                        false,
                        None,
                        |_| {}
                    )
                    .is_err(),
                    "legacy accepted {fen}"
                );
            }
        }
    }

    #[test]
    fn phase2_missing_members_invalid_name_and_index_length_are_explicit() {
        use chessdb::{
            metadata::{Fact, MetadataView, TextField},
            query::{Expr, MetadataAtom, RecordAtom},
            text::TextMatch,
        };
        let body = [0, 0, 15];
        let (_temp, path) = phase2_authored_fixture(&[(&body, 0)]);
        let cancel = Cancel::default();
        let original = fs::read(&path).unwrap();
        for ext in ["sn5", "sg5"] {
            let member = path.with_extension(ext);
            let bytes = fs::read(&member).unwrap();
            fs::remove_file(&member).unwrap();
            assert!(matches!(open(&path, &cancel), Err(Error::Io(_))));
            fs::write(&member, bytes).unwrap();
        }
        fs::write(&path, &original[..original.len() - 1]).unwrap();
        assert!(matches!(open(&path, &cancel), Err(Error::Corrupt(_))));
        let invalid = codec::si5::Row {
            ids: [7, 0, 0, 0, 0],
            length: 3,
            ..Default::default()
        };
        fs::write(&path, invalid.encode().unwrap()).unwrap();
        {
            let db = open(&path, &cancel).unwrap();
            db.read(&cancel, |s| {
                assert_eq!(
                    s.header(GameId(0))?.text(TextField::White),
                    Fact::Undecodable
                );
                let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                    field: TextField::White,
                    value: "P".into(),
                    mode: TextMatch::Exact,
                })));
                assert!(matches!(s.query_count(&q), Err(Error::Corrupt(_))));
                assert!(matches!(
                    s.read_record(GameId(0), &mut Scratch5::default()),
                    Err(Error::Corrupt(_))
                ));
                Ok(())
            })
            .unwrap();
        }
        let invalid = codec::si5::Row {
            length: 4,
            ..Default::default()
        };
        fs::write(&path, invalid.encode().unwrap()).unwrap();
        {
            let db = open(&path, &cancel).unwrap();
            db.read(&cancel, |s| {
                assert!(matches!(
                    s.read_record(GameId(0), &mut Scratch5::default()),
                    Err(Error::Corrupt(_))
                ));
                let q = Query::new(Expr::True);
                let target = query::ExactPosition::from_board(&gigachess::Board::startpos());
                assert!(s.opening_count(&q, &target).is_err());
                assert!(s.opening_statistics(&q, &target).is_err());
                assert!(s.prepare_reachability(8).is_err());
                assert!(s.reachability_info().is_none());
                Ok(())
            })
            .unwrap();
        }
        fs::write(&path, original).unwrap();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            assert!(s.read_record(GameId(0), &mut Scratch5::default()).is_ok());
            Ok(())
        })
        .unwrap();
    }

    // Review-only, hand-authored SI5 records. Expected IDs and branch paths
    // follow from the chess moves below, not a second native executor.
    #[test]
    fn independent_si5_semantic_acceptance_fixture() {
        use chessdb::{
            Fragment, Man, MoveNumbering,
            material::{Count, MaterialCondition},
            metadata::{DateRange, PartialDate},
            query::{
                BoardAtom, ExactPosition, Expr, FragmentCondition, MetadataAtom, PositionSearch,
                Projection, RecordAtom, VariationScope, Window,
            },
        };
        use gigachess::{Board, Color, Role};
        let (_temp, path) = Temp::fixture();
        // 0: e4 (d4 d5 (c5)) e5 (d5 exd5).
        // 1: e4 d5 exd5. 2: empty game. 3: deleted duplicate of 1.
        let bodies: [&[u8]; 4] = [
            &[
                0, 0, 0xcf, 13, 0xbf, 0xbf, 13, 0xaf, 11, 3, 14, 14, 0xcf, 13, 0xbf, 0xc0, 14, 15,
            ],
            &[0, 0, 0xcf, 0xbf, 0xc0, 15],
            &[0, 0, 15],
            &[0, 0, 0xcf, 0xbf, 0xc0, 15],
        ];
        let mut index = Vec::new();
        let mut game = Vec::new();
        let start_material = codec::logical_writer::material(&Board::startpos());
        for (i, body) in bodies.iter().enumerate() {
            let mut home = [0; 8];
            home[0] = [0xb3, 0xb4, 0, 0xb4][i];
            let row = codec::si5::Row {
                offset: game.len() as u64,
                length: body.len() as u32,
                plies: [2, 3, 0, 3][i],
                flags: if i == 3 { 8 } else { 0 },
                dates: [if i == 2 { 2025 } else { 2000 } << 9 | 33, 0],
                material: if i == 1 || i == 3 {
                    start_material - 1
                } else {
                    start_material
                },
                home_count: if i == 2 { 0 } else { 2 },
                home,
                ..Default::default()
            };
            index.extend_from_slice(&row.encode().unwrap());
            game.extend_from_slice(body);
        }
        fs::write(&path, index).unwrap();
        fs::write(path.with_extension("sg5"), game).unwrap();
        fs::write(path.with_extension("sn5"), b"\x08P\x09E\x0aS\x0bR").unwrap();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let target = |fen| ExactPosition::from_board(&gigachess::fen::parse_fen(fen).unwrap());
            let captured = target("rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2");
            let nested = target("rnbqkbnr/pp1ppppp/8/2p5/3P4/8/PPP1PPPP/RNBQKBNR w KQkq c6 0 2");
            let mut difference = MaterialCondition {
                difference: true,
                ..Default::default()
            };
            difference.black.pawns = Some(Count::exactly(-1));
            let mut mirrored = MaterialCondition {
                ignore_colours: true,
                ..Default::default()
            };
            mirrored.white.pawns = Some(Count::exactly(7));
            let mut seven = MaterialCondition::default();
            seven.black.pawns = Some(Count::exactly(7));
            let pawn = |square, color| (square, Man::Piece(color, Role::Pawn));
            let mut fragment = FragmentCondition::new(Fragment {
                men: vec![pawn(35, Color::White)],
            });
            fragment.alternatives = Fragment {
                men: vec![pawn(28, Color::White), pawn(52, Color::Black)],
            };
            fragment.exclude = Fragment {
                men: vec![pawn(35, Color::Black)],
            };
            let mut reflected = FragmentCondition::new(Fragment {
                men: vec![pawn(36, Color::White)],
            });
            reflected.mirror_vertical = true;
            let cases = [
                (Expr::atom(BoardAtom::Exact(captured.clone())), false),
                (Expr::atom(BoardAtom::Material(seven)), false),
                (Expr::atom(BoardAtom::Material(difference)), false),
                (Expr::atom(BoardAtom::Material(mirrored)), false),
                (Expr::atom(BoardAtom::Fragment(fragment)), false),
                (Expr::atom(BoardAtom::Fragment(reflected)), false),
                (
                    Expr::atom(BoardAtom::PawnMask {
                        color: Color::Black,
                        mask: 0x00f7000000000000,
                    }),
                    false,
                ),
                (
                    Expr::atom(BoardAtom::RoleCount {
                        color: Color::Black,
                        role: Role::Pawn,
                        min: 7,
                        max: 7,
                    })
                    .and(Expr::atom(BoardAtom::RoleCount {
                        color: Color::White,
                        role: Role::Pawn,
                        min: 8,
                        max: 8,
                    })),
                    false,
                ),
                (Expr::atom(BoardAtom::Exact(nested.clone())), true),
            ];
            let make = |expr, scope, length, numbering| -> query::Result<Query> {
                Ok(Query::new(Expr::atom(RecordAtom::Exists(
                    PositionSearch::new(expr, Window::new(1, 100, length, numbering, scope)?)?,
                ))))
            };
            for prepared in [false, true] {
                if prepared {
                    s.prepare_reachability(8)?;
                    s.prepare_material(8)?;
                    assert_eq!(s.reachability_info().unwrap().0, 3);
                    assert_eq!(s.material_info().unwrap().0, 3);
                }
                for (expr, nested_only) in &cases {
                    for scope in [VariationScope::Mainline, VariationScope::AllVariations] {
                        for numbering in [MoveNumbering::Relative, MoveNumbering::Fen] {
                            let q = make(expr.clone(), scope, 1, numbering)?;
                            let expected = match (nested_only, scope) {
                                (true, VariationScope::Mainline) => vec![],
                                (true, _) => vec![GameId(0)],
                                (false, VariationScope::Mainline) => vec![GameId(1)],
                                (false, _) => vec![GameId(0), GameId(1)],
                            };
                            let page = s.page(
                                &q,
                                &PageRequest::new(4)?.with_total(),
                                Cancellation::default(),
                            )?;
                            assert_eq!(page.ids, expected, "{q:?}");
                            assert_eq!(page.exact_total, Some(expected.len() as u64));
                            for workers in [1, 2, 4, 8] {
                                assert_eq!(
                                    s.query_count_parallel(&q, workers)?,
                                    expected.len() as u64
                                );
                            }
                        }
                    }
                }
                let q = make(
                    Expr::atom(BoardAtom::Exact(captured.clone())),
                    VariationScope::AllVariations,
                    2,
                    MoveNumbering::Relative,
                )?;
                assert_eq!(s.query_count(&q)?, 0);
                let q = make(
                    Expr::atom(BoardAtom::Exact(captured.clone())),
                    VariationScope::AllVariations,
                    1,
                    MoveNumbering::Relative,
                )?
                .with_projection(Projection::AllWitnesses);
                let branch = s
                    .record_witnesses(GameId(0), &q, Cancellation::default())?
                    .unwrap();
                assert_eq!(branch.len(), 1);
                assert_eq!(branch[0].variation, [1, 0]);
                assert_eq!(branch[0].ply, 3);
                assert_eq!(branch[0].next, None);
                let main = s
                    .record_witnesses(GameId(1), &q, Cancellation::default())?
                    .unwrap();
                assert_eq!(main.len(), 1);
                assert!(main[0].variation.is_empty());
                assert_eq!(main[0].ply, 3);
                assert!(
                    s.record_witnesses(GameId(3), &q, Cancellation::default())?
                        .is_none()
                );
                let q = make(
                    Expr::atom(BoardAtom::Exact(nested.clone())),
                    VariationScope::AllVariations,
                    1,
                    MoveNumbering::Relative,
                )?
                .with_projection(Projection::AllWitnesses);
                let witness = s
                    .record_witnesses(GameId(0), &q, Cancellation::default())?
                    .unwrap();
                assert_eq!(witness.len(), 1);
                assert_eq!(witness[0].variation, [0, 0, 1, 0]);
                assert_eq!(witness[0].ply, 2);
                let year = PartialDate {
                    year: 2000,
                    month: None,
                    day: None,
                };
                let date = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(
                    DateRange {
                        from: Some(year),
                        to: Some(year),
                    },
                ))));
                assert_eq!(s.opening_count(&date, &captured)?, 1);
                let rows = s.opening_rows(&date, &captured, &PageRequest::new(4)?.with_total())?;
                assert_eq!(rows.rows.len(), 1);
                assert_eq!(rows.rows[0].id, GameId(1));
                assert_eq!(rows.rows[0].next, None);
                assert_eq!(s.opening_statistics(&date, &captured)?.total, 1);
                // Unbounded exact membership is the distinct certified shortcut.
                let start = ExactPosition::from_board(&Board::startpos());
                for (position, expected) in [
                    (start.clone(), vec![GameId(0), GameId(1), GameId(2)]),
                    (captured.clone(), vec![GameId(1)]),
                    (nested.clone(), vec![]),
                ] {
                    let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                        Expr::atom(BoardAtom::Exact(position.clone())),
                        Window::new(
                            1,
                            u16::MAX,
                            1,
                            MoveNumbering::Relative,
                            VariationScope::Mainline,
                        )?,
                    )?)));
                    let page = s.page(
                        &q,
                        &PageRequest::new(4)?.with_total(),
                        Cancellation::default(),
                    )?;
                    assert_eq!(page.ids, expected);
                    assert_eq!(s.query_count_parallel(&q, 4)?, expected.len() as u64);
                    let all = Query::new(Expr::True);
                    assert_eq!(s.opening_count(&all, &position)?, expected.len() as u64);
                    let rows =
                        s.opening_rows(&all, &position, &PageRequest::new(4)?.with_total())?;
                    assert_eq!(rows.rows.iter().map(|r| r.id).collect::<Vec<_>>(), expected);
                }
                // Explicit ranked ordering and count-free resumption.
                let ranked = Query::new(Expr::True).with_sort(Sort::DateDescending);
                let mut request = PageRequest::new(1)?;
                let mut ranked_ids = Vec::new();
                loop {
                    let page = s.page(&ranked, &request, Cancellation::default())?;
                    assert_eq!(page.exact_total, None);
                    ranked_ids.extend(page.ids);
                    let Some(cursor) = page.next else {
                        break;
                    };
                    request = PageRequest::new(1)?.after(cursor);
                }
                assert_eq!(ranked_ids, [GameId(2), GameId(0), GameId(1)]);
                // A variation annotation combined with an existential board clause.
                let annotated =
                    Expr::atom(RecordAtom::Annotation(chessdb::annotation::Predicate::new(
                        chessdb::annotation::Scope::VariationMove,
                        chessdb::annotation::Criterion::Symbol(3),
                    )));
                let exists = make(
                    Expr::atom(BoardAtom::Exact(captured.clone())),
                    VariationScope::AllVariations,
                    1,
                    MoveNumbering::Relative,
                )?;
                let combined = Query::new(exists.expression().clone().and(annotated.clone()));
                let page = s.page(
                    &combined,
                    &PageRequest::new(4)?.with_total(),
                    Cancellation::default(),
                )?;
                assert_eq!(page.ids, [GameId(0)]);
                let alternative = Query::new(exists.expression().clone().or(annotated.negate()));
                assert_eq!(s.query_count(&alternative)?, 3);
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn independent_failed_si5_certificate_preparation_is_atomic() {
        let (_temp, path) = Temp::fixture();
        let material = codec::logical_writer::material(&gigachess::Board::startpos());
        let mut index = Vec::new();
        for i in 0..65 {
            let row = codec::si5::Row {
                offset: if i == 64 { 3 } else { 0 },
                length: 3,
                material,
                ..Default::default()
            };
            index.extend_from_slice(&row.encode().unwrap());
        }
        fs::write(&path, index).unwrap();
        fs::write(path.with_extension("sg5"), [0, 0, 15, 0, 0, 0xcf]).unwrap();
        fs::write(path.with_extension("sn5"), b"\x08P\x09E\x0aS\x0bR").unwrap();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            for workers in [1, 2, 4] {
                assert!(s.prepare_reachability_with_workers(16, workers).is_err());
                assert_eq!(s.reachability_info(), None);
                assert!(s.prepare_material_with_workers(16, workers).is_err());
                assert_eq!(s.material_info(), None);
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn all_opening_membership_matches_continuation_visitor() {
        use chessdb::query::{Expr, Projection};
        let (_temp, fixture) = Temp::fixture();
        let geometry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let q = Query::new(Expr::True);
        for path in [fixture, geometry] {
            let cancel = Cancel::default();
            let db = open(&path, &cancel).unwrap();
            db.read(&cancel, |s| {
                for prepared in [false, true] {
                    if prepared {
                        s.prepare_reachability(1024)?;
                    }
                    for fen in [
                        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
                    ] {
                        let target = query::ExactPosition::from_board(
                            &gigachess::fen::parse_fen(fen).unwrap(),
                        );
                        let mut expected = 0;
                        s.visit_opening(&q, &target, 0, |_, _| {
                            expected += 1;
                            Ok(true)
                        })?;
                        assert_eq!(s.opening_count(&q, &target)?, expected);
                        assert_eq!(s.opening_statistics(&q, &target)?.total, expected);
                        assert!(
                            s.opening_count(
                                &q.clone().with_projection(Projection::AllWitnesses),
                                &target
                            )
                            .is_err()
                        );
                    }
                }
                cancel.cancel();
                let root = query::ExactPosition::from_board(&gigachess::Board::startpos());
                assert_eq!(s.opening_count(&q, &root), Err(Error::Cancelled));
                Ok(())
            })
            .unwrap();
        }
        let (_temp, path) = phase2_authored_fixture(&[(&[0, 0, 0xcf], 0)]);
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let root = query::ExactPosition::from_board(&gigachess::Board::startpos());
            let expected = s.visit_opening(&q, &root, 0, |_, _| Ok(true));
            assert!(expected.is_err());
            assert_eq!(s.opening_count(&q, &root).map(|_| ()), expected);
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn date_opening_count_matches_existing_rows_and_statistics() {
        use chessdb::{
            metadata::{DateRange, PartialDate},
            query::{Expr, MetadataAtom, RecordAtom},
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let target = query::ExactPosition::from_board(&gigachess::Board::startpos());
            for prepared in [false, true] {
                if prepared {
                    s.prepare_reachability(1024)?;
                }
                for (from, to) in [(1900, 2100), (1990, 2020), (2025, 2026)] {
                    let range = DateRange {
                        from: Some(PartialDate {
                            year: from,
                            month: None,
                            day: None,
                        }),
                        to: Some(PartialDate {
                            year: to,
                            month: None,
                            day: None,
                        }),
                    };
                    for atom in [MetadataAtom::Date(range), MetadataAtom::EventDate(range)] {
                        for negated in [false, true] {
                            let e = Expr::atom(RecordAtom::Metadata(atom.clone()));
                            let q = Query::new(if negated { e.negate() } else { e });
                            let mut reference = 0;
                            s.visit_opening(&q, &target, 0, |_, _| {
                                reference += 1;
                                Ok(true)
                            })?;
                            assert_eq!(s.opening_count(&q, &target)?, reference);
                            assert_eq!(s.opening_statistics(&q, &target)?.total, reference);
                        }
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn independent_geometry_material_query_matrix() {
        use chessdb::{
            MoveNumbering,
            material::{Count, MaterialCondition},
            query::{BoardAtom, Expr, PositionSearch, RecordAtom, VariationScope, Window},
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let mut queries = Vec::new();
            for n in [0, 1, 2] {
                for len in [1, 2, 4] {
                    for scope in [VariationScope::Mainline, VariationScope::AllVariations] {
                        for numbering in [MoveNumbering::Relative, MoveNumbering::Fen] {
                            let mut m = MaterialCondition::default();
                            m.white.queens = Some(Count::exactly(n));
                            m.black.rooks = Some(Count::exactly(2));
                            let p = PositionSearch::new(
                                Expr::atom(BoardAtom::Material(m)),
                                Window::new(1, 100, len, numbering, scope)?,
                            )?;
                            queries.push(Query::new(Expr::atom(RecordAtom::Exists(p))));
                        }
                    }
                }
            }
            let mut reader = s.source.sequential(1 << 20).map_err(source_error)?;
            let request = PageRequest::new(s.source.len())?.with_total();
            let mut expected = Vec::new();
            for q in &queries {
                let plan = search::compile_reference(q)?;
                let mut reference = search::Executor::shared(&plan);
                let mut ids = Vec::new();
                for i in 0..s.source.len() {
                    let id = GameId(i as u64);
                    let h = s.header(id)?;
                    let body = reader.record_bytes(i).map_err(source_error)?;
                    if reference
                        .evaluate5(
                            id,
                            &h,
                            s.source.encoding(),
                            || Ok(body),
                            Cancellation::default(),
                        )?
                        .0
                    {
                        ids.push(id);
                    }
                }
                let page = s.page(q, &request, Cancellation::default())?;
                assert_eq!(page.ids, ids, "unprepared {q:?}");
                assert_eq!(page.exact_total, Some(ids.len() as u64));
                expected.push(ids);
            }
            s.prepare_material_with_workers(1024, 4)?;
            for (q, ids) in queries.iter().zip(expected) {
                let page = s.page(q, &request, Cancellation::default())?;
                assert_eq!(page.ids, ids, "prepared {q:?}");
                assert_eq!(page.exact_total, Some(ids.len() as u64));
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn scalar_elo_selection_matches_reference() {
        use chessdb::{
            metadata::{PlayerSide, RatingKind},
            query::{Expr, MetadataAtom, RecordAtom},
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            for (min, max) in [
                (Some(0), None),
                (Some(0), Some(0)),
                (Some(1800), Some(2400)),
                (Some(3000), None),
                (None, Some(4000)),
            ] {
                let atom = |side| {
                    Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
                        side,
                        kind: RatingKind::ELO,
                        min,
                        max,
                    }))
                };
                for expr in [
                    atom(PlayerSide::White),
                    atom(PlayerSide::Black),
                    Expr::All(vec![atom(PlayerSide::White), atom(PlayerSide::Black)]),
                ] {
                    let q = Query::new(expr);
                    let plan = search::compile_reference(&q)?;
                    let mut reference = search::Executor::shared(&plan);
                    let native = search::EloSelection::compile_validated(&q).unwrap();
                    for i in 0..s.source.len() {
                        let id = GameId(i as u64);
                        let h = s.header(id)?;
                        let expected = reference
                            .evaluate5(
                                id,
                                &h,
                                s.source.encoding(),
                                || panic!("metadata must not read body"),
                                Cancellation::default(),
                            )
                            .map(|v| v.0);
                        assert_eq!(
                            native.evaluate(h.row()),
                            expected,
                            "rating query {q:?} record {i}"
                        );
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn dictionary_text_selection_matches_reference() {
        use chessdb::{
            query::{Expr, MetadataAtom, RecordAtom},
            text::TextMatch,
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            for field in [
                TextField::White,
                TextField::Black,
                TextField::Event,
                TextField::Site,
                TextField::Round,
            ] {
                for mode in [TextMatch::Exact, TextMatch::Prefix, TextMatch::Contains] {
                    for value in ["geometry", "?", "é", "1", "a"] {
                        for negated in [false, true] {
                            let e = Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                                field,
                                value: value.into(),
                                mode,
                            }));
                            let q = Query::new(if negated { e.negate() } else { e });
                            let plan = search::compile_reference(&q)?;
                            let mut reference = search::Executor::shared(&plan);
                            let mut native = NameSelection::compile(&q, s.source.names())?.unwrap();
                            for i in 0..s.source.len() {
                                let id = GameId(i as u64);
                                let h = s.header(id)?;
                                let expected = reference
                                    .evaluate5(
                                        id,
                                        &h,
                                        s.source.encoding(),
                                        || panic!("metadata must not read body"),
                                        Cancellation::default(),
                                    )
                                    .map(|v| v.0)
                                    .map_err(Error::from);
                                let actual =
                                    native.matches(h.row(), s.source.names(), s.source.encoding());
                                assert_eq!(
                                    actual, expected,
                                    "{field:?} {mode:?} {value} {negated} {i}"
                                );
                            }
                        }
                    }
                }
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn exact_count_matches_page_and_rejects_corrupt_suffix() {
        use chessdb::{
            MoveNumbering,
            query::{
                BoardAtom, ExactPosition, Expr, PositionSearch, RecordAtom, VariationScope, Window,
            },
        };
        let target = ExactPosition::from_board(&gigachess::Board::startpos());
        let q = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(BoardAtom::Exact(target)),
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
        let (_temp, path) = Temp::fixture();
        let geometry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        for path in [geometry, path] {
            let cancel = Cancel::default();
            let db = open(&path, &cancel).unwrap();
            db.read(&cancel, |s| {
                let expected = s
                    .page(&q, &PageRequest::count_only(), Cancellation::default())?
                    .exact_total
                    .unwrap();
                assert_eq!(s.query_count(&q)?, expected);
                s.prepare_reachability(1 << 20)?;
                assert_eq!(s.query_count(&q)?, expected);
                cancel.cancel();
                assert_eq!(s.query_count(&q), Err(Error::Cancelled));
                Ok(())
            })
            .unwrap();
        }
        // The root already matches, but the malformed later move must
        // still fail in both unprepared paths.
        let (_temp, path) = phase2_authored_fixture(&[(&[0, 0, 0xcf], 0)]);
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let expected = s
                .page(&q, &PageRequest::count_only(), Cancellation::default())
                .map(|p| p.exact_total.unwrap());
            assert!(expected.is_err());
            assert_eq!(s.query_count(&q), expected);
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn direct_date_field_counts_match_pages_including_invalid_dates() {
        use chessdb::{
            metadata::{DateRange, PartialDate},
            query::{Expr, MetadataAtom, RecordAtom},
        };
        let (_temp, path) = Temp::fixture();
        let original = fs::read(&path).unwrap();
        let index = codec::si5::Index::parse(&original).unwrap();
        let mut rows = Vec::new();
        let pack = |y: u32, m: u32, d: u32| (y << 9) | (m << 5) | d;
        for (i, (game, event, deleted)) in [
            (pack(2000, 2, 29), pack(1999, 0, 0), false),
            (0, pack(2020, 1, 1), false),
            (pack(2001, 13, 1), pack(2020, 2, 30), true),
            (pack(2010, 0, 0), 0, false),
        ]
        .into_iter()
        .enumerate()
        {
            let mut row = index.view(i % 3).unwrap().decode().encode().unwrap();
            // Change only the two date fields, preserving rating bits.
            for (offset, date) in [(20, game), (24, event)] {
                let raw = u32::from_le_bytes(row[offset..offset + 4].try_into().unwrap());
                row[offset..offset + 4].copy_from_slice(&((raw & !0xfffff) | date).to_le_bytes());
            }
            let flags = u32::from_le_bytes(row[28..32].try_into().unwrap());
            row[28..32]
                .copy_from_slice(&((flags & !8) | if deleted { 8 } else { 0 }).to_le_bytes());
            rows.extend_from_slice(&row);
        }
        let verify = |bytes: &[u8]| {
            fs::write(&path, bytes).unwrap();
            let cancel = Cancel::default();
            let db = open(&path, &cancel).unwrap();
            db.read(&cancel, |s| {
                for (from, to) in [
                    (None, None),
                    (Some(1999), Some(2005)),
                    (Some(2020), Some(2020)),
                ] {
                    let date = |year| PartialDate {
                        year,
                        month: None,
                        day: None,
                    };
                    let range = DateRange {
                        from: from.map(date),
                        to: to.map(date),
                    };
                    for atom in [MetadataAtom::Date(range), MetadataAtom::EventDate(range)] {
                        let expr = Expr::atom(RecordAtom::Metadata(atom));
                        for q in [Query::new(expr.clone()), Query::new(expr.negate())] {
                            let expected = s
                                .page(&q, &PageRequest::count_only(), Cancellation::default())
                                .map(|p| p.exact_total.unwrap());
                            assert_eq!(s.query_count(&q), expected, "{q:?}");
                        }
                    }
                }
                Ok(())
            })
            .unwrap();
        };
        verify(&rows);
        // Undelete the invalid date row: errors must match the old path.
        rows[2 * 56 + 28] &= !8;
        verify(&rows);
    }
    #[test]
    fn direct_metadata_counts_match_ordered_pages() {
        use chessdb::{
            metadata::{PlayerSide, RatingKind},
            query::{Expr, MetadataAtom, RecordAtom},
            text::TextMatch,
        };
        let (_temp, deleted) = Temp::fixture();
        let geometry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        for path in [geometry, deleted] {
            let cancel = Cancel::default();
            let db = open(&path, &cancel).unwrap();
            db.read(&cancel, |s| {
                let compare = |q: Query| {
                    let expected = s
                        .page(&q, &PageRequest::count_only(), Cancellation::default())
                        .map(|p| p.exact_total.unwrap());
                    assert_eq!(s.query_count(&q), expected, "{q:?}");
                };
                for (min, max) in [(None, None), (Some(0), Some(0)), (Some(1800), Some(2400))] {
                    let atom = |side| {
                        Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
                            side,
                            kind: RatingKind::ELO,
                            min,
                            max,
                        }))
                    };
                    compare(Query::new(atom(PlayerSide::White)));
                    compare(Query::new(atom(PlayerSide::Black)));
                    compare(Query::new(Expr::All(vec![
                        atom(PlayerSide::White),
                        atom(PlayerSide::Black),
                    ])));
                }
                for field in [
                    TextField::White,
                    TextField::Black,
                    TextField::Event,
                    TextField::Site,
                    TextField::Round,
                ] {
                    for mode in [TextMatch::Exact, TextMatch::Prefix, TextMatch::Contains] {
                        for value in ["geometry", "?", "é", "a", ""] {
                            let e = Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                                field,
                                value: value.into(),
                                mode,
                            }));
                            compare(Query::new(e.clone()));
                            compare(Query::new(e.negate()));
                        }
                    }
                }
                cancel.cancel();
                let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
                    side: PlayerSide::White,
                    kind: RatingKind::ELO,
                    min: Some(1),
                    max: None,
                })));
                assert_eq!(s.query_count(&q), Err(Error::Cancelled));
                Ok(())
            })
            .unwrap();
        }
    }
    #[test]
    fn canonical_session_profiles_and_lifecycle() {
        let (_temp, path) = Temp::fixture();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        let cursor = db
            .read(&cancel, |s| {
                assert_eq!(s.profiles(), &PROFILES);
                assert_eq!(s.consistency(), Consistency::ImmutableByContract);
                let first = s.browse(Eligibility::Games, &PageRequest::new(1)?)?;
                assert_eq!(first.ids, [GameId(0)]);
                assert_eq!(first.exact_total, None);
                let cursor = first.next.unwrap();
                let next = s.browse(
                    Eligibility::Games,
                    &PageRequest::new(1)?.after(cursor.clone()),
                )?;
                assert_eq!(next.ids, [GameId(2)]);
                assert!(next.next.is_none());
                assert_eq!(
                    s.browse(Eligibility::Games, &PageRequest::count_only())?
                        .exact_total,
                    Some(2)
                );
                assert_eq!(
                    s.browse_selected(
                        Eligibility::Games,
                        StateSelection::MarkedDeleted,
                        &PageRequest::new(3)?.with_total()
                    )?
                    .ids,
                    [GameId(1)]
                );
                assert_eq!(
                    s.record_identity(GameId(1))?.state,
                    RecordState::MarkedDeleted
                );
                assert_eq!(
                    s.read_record(GameId(1), &mut Scratch5::default()),
                    Err(Error::NotFound)
                );
                let deleted = s.read_selected(GameId(1), &mut Scratch5::default())?;
                assert_eq!(deleted.state, RecordState::MarkedDeleted);
                assert!(deleted.record.game.start.board()?.is_chess960());
                assert_eq!(deleted.record.game.header.id, GameId(1));
                assert_eq!(
                    deleted
                        .record
                        .attributes
                        .provenance
                        .as_ref()
                        .unwrap()
                        .source_record(),
                    Some(GameId(1))
                );
                let h = s.header(GameId(1))?;
                for side in [PlayerSide::White, PlayerSide::Black] {
                    for kind in RatingKind::all() {
                        assert_eq!(h.rating(side, kind), deleted.record.rating(side, kind));
                    }
                }
                assert_eq!(
                    deleted.coverage.summary().inventory(),
                    chessdb::annotation::Inventory::NativeSource
                );
                let mut ids = Vec::new();
                let catalogue = s
                    .stream_records(Eligibility::Games, |r| {
                        ids.push(r.record.game.header.id);
                        Ok::<_, Error>(())
                    })
                    .map_err(|e| Error::Internal(e.to_string()))?;
                assert_eq!(ids, [GameId(0), GameId(2)]);
                assert_eq!(catalogue.active.games, 2);
                assert_eq!(catalogue.marked_deleted.games, 1);
                assert_eq!(catalogue.selected, 2);
                let mut count = 0;
                assert!(matches!(
                    s.stream_records(Eligibility::Games, |_| {
                        count += 1;
                        Err("consumer rejected")
                    }),
                    Err(VisitError::Visitor("consumer rejected"))
                ));
                assert_eq!(count, 1);
                let requested = [GameId(2), GameId(0), GameId(2), GameId(1)];
                let fields = [Field::Text(TextField::White)];
                let mut visitor = Visitor {
                    ids: Vec::new(),
                    fail_after: None,
                };
                s.visit_headers(header::Request::indexed(&requested, &fields), &mut visitor)
                    .unwrap();
                assert_eq!(visitor.ids, requested);
                visitor.ids.clear();
                visitor.fail_after = Some(2);
                assert!(matches!(
                    s.visit_headers(header::Request::indexed(&requested, &fields), &mut visitor),
                    Err(VisitError::Visitor("visitor failure"))
                ));
                assert_eq!(visitor.ids, requested[..2]);
                visitor.ids.clear();
                assert!(matches!(
                    s.visit_headers(
                        header::Request::indexed(
                            &requested,
                            &[Field::Number(NumberField::MainlinePlies)]
                        ),
                        &mut visitor
                    ),
                    Err(VisitError::Request(Error::Unsupported(_)))
                ));
                assert!(visitor.ids.is_empty());
                Ok(cursor)
            })
            .unwrap();
        let other = open(&path, &cancel).unwrap();
        assert!(matches!(
            other.read(&cancel, |s| s
                .browse(Eligibility::Games, &PageRequest::new(1)?.after(cursor))),
            Err(Error::StaleCursor)
        ));
    }

    #[test]
    fn parallel_certificates_match_serial_every_bit() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let serial = open(&path, &cancel).unwrap();
        serial
            .read(&cancel, |s| {
                s.prepare_reachability(16)?;
                s.prepare_material(16)
            })
            .unwrap();
        for workers in [2, 4, 8] {
            let candidate = open(&path, &cancel).unwrap();
            candidate
                .read(&cancel, |s| {
                    assert!(matches!(
                        s.prepare_material_with_workers(16, 0),
                        Err(Error::Invalid(_))
                    ));
                    assert_eq!(
                        s.prepare_reachability_with_workers(15, workers),
                        Err(Error::ResourceLimit)
                    );
                    assert_eq!(s.reachability_info(), None);
                    let guard = s.parallel_lock.lock().unwrap();
                    assert_eq!(
                        s.prepare_material_with_workers(16, workers),
                        Err(Error::Busy)
                    );
                    assert_eq!(s.material_info(), None);
                    drop(guard);
                    s.prepare_reachability_with_workers(16, workers)?;
                    s.prepare_material_with_workers(16, workers)?;
                    for i in 0..s.source.len() {
                        assert_eq!(
                            serial.reachability.get().unwrap().contains(i),
                            s.reachability.get().unwrap().contains(i)
                        );
                        assert_eq!(
                            serial.material.get().unwrap().contains(i),
                            s.material.get().unwrap().contains(i)
                        );
                    }
                    Ok(())
                })
                .unwrap();
        }
    }
    #[test]
    fn certified_material_bounds_standard_start() {
        let raw = codec::logical_writer::material(&gigachess::Board::startpos());
        let bounds = material_bounds(raw);
        assert_eq!(bounds.min, bounds.max);
        let mut q = chessdb::material::MaterialCondition::default();
        q.white.queens = Some(chessdb::material::Count::exactly(0));
        let m = chessdb_exec::material::Material::new(&q).unwrap();
        assert!(!m.may_match_bounds(&bounds));
        assert!(
            chessdb_exec::material::Material::new(&Default::default())
                .unwrap()
                .may_match_bounds(&bounds)
        );
    }
    #[test]
    fn borrowed_moves2_matches_owned_geometry_and_reuses_scratch() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let mut native = s.source.sequential(128 << 10).map_err(source_error)?;
            let mut scratch = source5::MainlineScratch::default();
            let mut owned = Scratch5::default();
            for i in (0..s.source.len()).chain((0..s.source.len()).rev()) {
                let record = native.record_input(i).map_err(source_error)?;
                let view = record.mainline(&mut scratch, None).map_err(source_error)?;
                let expected = s.read_record(GameId(i as u64), &mut owned)?;
                assert_eq!(view.start, expected.record.game.start.board()?);
                assert!(
                    view.words.iter().copied().eq(expected
                        .record
                        .game
                        .line
                        .moves
                        .iter()
                        .map(|n| n.word))
                );
                assert!(matches!(
                    record.mainline(&mut scratch, Some(&|| true)),
                    Err(crate::source::Error::Codec(codec::Error::Cancelled))
                ));
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn shared_variant_queries_match_owned_native_board_replay() {
        use chessdb::{
            MoveNumbering,
            annotation::{Criterion, Predicate, Scope},
            query::{
                BoardAtom, ExactPosition, Expr, PositionSearch, Projection, RecordAtom,
                VariationScope, Window,
            },
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let mut scratch = Scratch5::default();
            let first = s.read_record(GameId(0), &mut scratch)?;
            let mut board = first.record.game.start.board()?;
            board
                .play(gigachess::Move::from_word(
                    first.record.game.line.moves[0].word,
                ))
                .unwrap();
            let target = ExactPosition::from_board(&board);
            let mut expected = Vec::new();
            for i in 0..112 {
                let id = GameId(i);
                let r = s.read_record(id, &mut scratch)?;
                let mut b = r.record.game.start.board()?;
                let mut hits = Vec::new();
                for (ply, m) in r.record.game.line.moves.iter().enumerate() {
                    if target.holds(&b) {
                        hits.push((ply as u32, Some(m.word)));
                    }
                    b.play(gigachess::Move::from_word(m.word)).unwrap();
                }
                if target.holds(&b) {
                    hits.push((r.record.game.line.moves.len() as u32, None));
                }
                if !hits.is_empty() {
                    expected.push((id, hits));
                }
            }
            assert!(expected.iter().any(|(id, _)| *id == GameId(0)));
            for scope in [VariationScope::Mainline, VariationScope::AllVariations] {
                let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                    Expr::atom(BoardAtom::Exact(target.clone())),
                    Window::new(1, u16::MAX, 1, MoveNumbering::Relative, scope)?,
                )?)));
                let plan = search::compile(&q)?;
                let mut reference = search::Executor::shared(&plan);
                let mut native = search::Executor::new(&plan);
                let mut raw = source5::Scratch::default();
                for i in 0..112 {
                    let id = GameId(i);
                    let view = s.header(id)?;
                    let body = s
                        .source
                        .record_bytes(i as usize, &mut raw)
                        .map_err(source_error)?;
                    let a = reference
                        .evaluate5(
                            id,
                            &view,
                            s.source.encoding(),
                            || Ok(body),
                            Cancellation::default(),
                        )?
                        .0;
                    let b = native
                        .evaluate5(
                            id,
                            &view,
                            s.source.encoding(),
                            || Ok(body),
                            Cancellation::default(),
                        )?
                        .0;
                    assert_eq!(a, b, "query parity {i} {scope:?}");
                }
                let page = s.page(
                    &q,
                    &PageRequest::new(112)?.with_total(),
                    Cancellation::default(),
                )?;
                assert_eq!(
                    page.ids,
                    expected.iter().map(|(id, _)| *id).collect::<Vec<_>>()
                );
                assert_eq!(page.exact_total, Some(expected.len() as u64));
                assert_eq!(s.query_count(&q)?, expected.len() as u64);
                let q = q.with_projection(Projection::AllWitnesses);
                for (id, hits) in &expected {
                    let witnesses = s
                        .record_witnesses(*id, &q, Cancellation::default())?
                        .unwrap();
                    assert!(
                        witnesses
                            .iter()
                            .all(|w| w.variation.is_empty() && w.game == *id)
                    );
                    assert_eq!(
                        witnesses
                            .iter()
                            .map(|w| (w.ply, w.next))
                            .collect::<Vec<_>>(),
                        *hits
                    );
                }
            }
            for scope in [VariationScope::Mainline, VariationScope::AllVariations] {
                let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                    Expr::atom(BoardAtom::Exact(target.clone())),
                    Window::new(1, u16::MAX, 1, MoveNumbering::Relative, scope)?,
                )?)));
                let expected = s.query_count(&q)?;
                for workers in [1, 2, 4, 8] {
                    assert_eq!(s.query_count_parallel(&q, workers)?, expected);
                }
                assert!(matches!(
                    s.query_count_parallel(&q, 0),
                    Err(Error::Invalid(_))
                ));
                assert!(matches!(
                    s.query_count_parallel(&q, 9),
                    Err(Error::Invalid(_))
                ));
                let guard = s.parallel_lock.lock().unwrap();
                assert_eq!(s.query_count_parallel(&q, 2), Err(Error::Busy));
                drop(guard);
            }
            let material_queries = [0, 1, 2]
                .into_iter()
                .map(|n| {
                    let mut m = chessdb::material::MaterialCondition::default();
                    m.white.queens = Some(chessdb::material::Count::exactly(n));
                    Ok(Query::new(Expr::atom(RecordAtom::Exists(
                        PositionSearch::new(
                            Expr::atom(BoardAtom::Material(m)),
                            Window::new(
                                1,
                                u16::MAX,
                                1,
                                MoveNumbering::Relative,
                                VariationScope::Mainline,
                            )?,
                        )?,
                    ))))
                })
                .collect::<query::Result<Vec<_>>>()?;
            let before = material_queries
                .iter()
                .map(|q| s.query_count(q))
                .collect::<Result<Vec<_>>>()?;
            assert_eq!(s.prepare_material(0), Err(Error::ResourceLimit));
            assert_eq!(s.material_info(), None);
            s.prepare_material(16)?;
            for (q, expected) in material_queries.iter().zip(before) {
                assert_eq!(s.query_count(q)?, expected);
            }
            assert_eq!(s.reachability_info(), None);
            assert_eq!(s.prepare_reachability(0), Err(Error::ResourceLimit));
            assert_eq!(s.reachability_info(), None);
            s.prepare_reachability(16)?;
            let (certified, bytes) = s.reachability_info().unwrap();
            assert!(certified <= 112 && bytes <= 16);
            let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
                Expr::atom(BoardAtom::Exact(target.clone())),
                Window::new(
                    1,
                    u16::MAX,
                    1,
                    MoveNumbering::Relative,
                    VariationScope::Mainline,
                )?,
            )?)));
            assert_eq!(s.query_count(&q)?, expected.len() as u64);
            let selection = Query::new(Expr::True);
            let expected_rows = expected
                .iter()
                .map(|(id, hits)| query::ExplorerRow {
                    id: *id,
                    ply: hits[0].0,
                    next: hits[0].1,
                })
                .collect::<Vec<_>>();
            let stats = s.opening_statistics(&selection, &target)?;
            assert_eq!(stats.total, expected_rows.len() as u64);
            assert_eq!(s.opening_count(&selection, &target)?, stats.total);
            let mut expected_stats =
                std::collections::BTreeMap::<Option<u16>, query::ExplorerStats>::new();
            for row in &expected_rows {
                let r = s.read_record(row.id, &mut scratch)?;
                expected_stats
                    .entry(row.next)
                    .or_default()
                    .observe(&r.record)?;
            }
            assert_eq!(stats.continuations, expected_stats);
            let all = s.opening_rows(&selection, &target, &PageRequest::new(112)?.with_total())?;
            assert_eq!(all.rows, expected_rows);
            assert_eq!(all.page.exact_total, Some(stats.total));
            let mut page = s.opening_rows(&selection, &target, &PageRequest::new(1)?)?;
            assert_eq!(page.page.exact_total, None);
            let mut paged = page.rows;
            while let Some(cursor) = page.page.next {
                page = s.opening_rows(&selection, &target, &PageRequest::new(1)?.after(cursor))?;
                assert_eq!(page.page.exact_total, None);
                paged.extend(page.rows);
            }
            assert_eq!(paged, expected_rows);
            let ranked = s.opening_rows(
                &selection.clone().with_sort(Sort::DateDescending),
                &target,
                &PageRequest::new(112)?.with_total(),
            )?;
            assert_eq!(ranked.rows.len(), expected_rows.len());
            assert_eq!(ranked.page.exact_total, Some(stats.total));
            assert_eq!(s.opening_count(&Query::new(Expr::False), &target)?, 0);
            let q = Query::new(Expr::atom(RecordAtom::Annotation(Predicate::new(
                Scope::Initial,
                Criterion::Text {
                    value: "initial".into(),
                    mode: chessdb::text::TextMatch::Contains,
                },
            ))));
            assert_eq!(s.query_count(&q)?, 112);
            assert!(matches!(
                s.opening_count(&q, &target),
                Err(Error::Unsupported(_))
            ));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn provisional_body_cannot_escape_as_owned_success() {
        let (_temp, path) = Temp::fixture();
        let mut bytes = fs::read(&path).unwrap();
        let index = codec::si5::Index::parse(&bytes).unwrap();
        let mut row = index.view(0).unwrap().decode();
        row.length = 1;
        bytes[..56].copy_from_slice(&row.encode().unwrap());
        fs::write(&path, bytes).unwrap();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            let mut raw = source5::Scratch::default();
            assert!(s.source.record(0, &mut raw, None).is_err());
            assert!(s.read_record(GameId(0), &mut Scratch5::default()).is_err());
            let mut delivered = 0;
            assert!(matches!(
                s.stream_records(Eligibility::Games, |_| {
                    delivered += 1;
                    Ok::<_, Error>(())
                }),
                Err(VisitError::Driver(_))
            ));
            assert_eq!(delivered, 0);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn cancellation_and_mutation_do_not_publish_success() {
        let (_temp, path) = Temp::fixture();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            cancel.cancel();
            assert_eq!(
                s.read_record(GameId(0), &mut Scratch5::default()),
                Err(Error::Cancelled)
            );
            assert!(matches!(
                s.stream_records(Eligibility::Games, |_| Ok::<_, Error>(())),
                Err(VisitError::Driver(Error::Cancelled))
            ));
            // Callback explicitly handled cancellation, as in SI3/4.
            Ok(())
        })
        .unwrap();
        assert!(matches!(
            db.read(&cancel, |_| Ok(())),
            Err(Error::Cancelled)
        ));
        assert!(matches!(open(&path, &cancel), Err(Error::Cancelled)));
        let fresh = Cancel::default();
        assert_eq!(
            db.read(&fresh, |s| {
                let _ = s.read_record(GameId(0), &mut Scratch5::default())?;
                fs::write(path.with_extension("sg5"), [0u8]).unwrap();
                Ok(())
            }),
            Err(Error::Conflict)
        );
    }
}
