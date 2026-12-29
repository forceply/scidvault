//! Shared ChessDB query execution over native Board96/moves2 replay.
//! This is internal until the complete capability matrix is qualified.
use chessdb_exec::query::{MainlineKernel, MainlineKernelState, ReplayPlan, ReplayState};

use crate::{
    codec::{self, Event, IndexRecord, Names},
    metadata_projection::{HeaderView, HeaderView5, RowFacts},
};
use chessdb::{
    GameId, MoveNumbering, OccurrenceRef,
    lifecycle::StateSelection,
    metadata::{
        CompiledDateRange, CountUnit, EcoScheme, Fact, Field, MetadataView, NumberField, TextField,
    },
    query::{
        BoardAtom, Cancellation, Capabilities, Eligibility, ExactPosition, Expr, MetadataAtom,
        MoveLabels, Projection, Query, QueryError, RecordAtom, Sort, Truth, VariationScope,
    },
};
#[cfg(test)]
use gigachess::Board;

pub(crate) struct MainlineCaps;
impl Capabilities for MainlineCaps {
    fn annotation_inventory(&self) -> chessdb::annotation::Inventory {
        chessdb::annotation::Inventory::NativeSource
    }
    fn annotation(&self, p: &chessdb::annotation::Predicate) -> bool {
        crate::annotations::supports(p)
    }
    fn field(&self, f: Field) -> bool {
        if let Field::Rating(_, kind) = f {
            return crate::metadata_projection::supports_rating(kind);
        }
        matches!(
            f,
            Field::Text(
                TextField::White
                    | TextField::Black
                    | TextField::Event
                    | TextField::Site
                    | TextField::Round
                    | TextField::Eco
            ) | Field::Number(NumberField::Year | NumberField::MainlinePlies)
                | Field::Date
                | Field::EventDate
                | Field::Score
                | Field::EcoCode
                | Field::ReportedCount(CountUnit::Plies)
        )
    }
    fn eco_scheme(&self, s: EcoScheme) -> bool {
        s == EcoScheme::Scid
    }
    fn eligibility(&self, s: Eligibility) -> bool {
        s == Eligibility::Games
    }
    fn state(&self, s: StateSelection) -> bool {
        s == StateSelection::Active
    }
    fn sort(&self, s: Sort) -> bool {
        matches!(
            s,
            Sort::Id
                | Sort::YearAscending
                | Sort::YearDescending
                | Sort::WhiteEloDescending
                | Sort::BlackEloDescending
                | Sort::StrongestDescending
                | Sort::DateAscending
                | Sort::DateDescending
        )
    }
    fn projection(&self, p: Projection) -> bool {
        matches!(
            p,
            Projection::Ids | Projection::FirstWitnessPerClause | Projection::AllWitnesses
        )
    }
    fn record_atom(&self, a: &RecordAtom) -> bool {
        matches!(
            a,
            RecordAtom::Metadata(_)
                | RecordAtom::Exists(_)
                | RecordAtom::Terminal(_)
                | RecordAtom::Annotation(_)
        )
    }
    fn variation_scope(&self, s: VariationScope) -> bool {
        matches!(s, VariationScope::Mainline | VariationScope::AllVariations)
    }
    fn board_atom(&self, a: &BoardAtom) -> bool {
        matches!(
            a,
            BoardAtom::Exact(_)
                | BoardAtom::Material(_)
                | BoardAtom::Fragment(_)
                | BoardAtom::RoleCount { .. }
                | BoardAtom::PawnMask { .. }
        )
    }
}
#[derive(Clone, Copy)]
struct NumericRange {
    side: chessdb::metadata::PlayerSide,
    min: Option<u32>,
    max: Option<u32>,
}
impl NumericRange {
    fn from_atom(expr: &Expr<RecordAtom>) -> Option<Self> {
        if let Expr::Atom(RecordAtom::Metadata(MetadataAtom::Rating {
            side,
            kind,
            min,
            max,
        })) = expr
            && *kind == chessdb::metadata::RatingKind::ELO
        {
            return Some(Self {
                side: *side,
                min: *min,
                max: *max,
            });
        }
        None
    }
    #[inline]
    fn evaluate(self, view: &impl MetadataView) -> chessdb::query::Result<Truth> {
        self.evaluate_fact(view.rating(self.side, chessdb::metadata::RatingKind::ELO))
    }
    #[inline]
    fn evaluate_fact(self, fact: Fact<u32>) -> chessdb::query::Result<Truth> {
        match fact {
            Fact::Value(v) => Ok(Truth::known(
                self.min.is_none_or(|n| v >= n) && self.max.is_none_or(|n| v <= n),
            )),
            Fact::Missing => Ok(Truth::Unknown),
            Fact::Undecodable => Err(QueryError::Undecodable("metadata field")),
            Fact::Unsupported => Err(QueryError::Unsupported("metadata field")),
        }
    }
}
// Preserve left-to-right short circuit; Unknown still observes the RHS.
#[inline]
fn evaluate_elo(
    a: NumericRange,
    b: Option<NumericRange>,
    view: &impl MetadataView,
) -> chessdb::query::Result<bool> {
    let first = a.evaluate(view)?;
    if first == Truth::No {
        return Ok(false);
    }
    let second = match b {
        Some(b) => b.evaluate(view)?,
        None => Truth::Yes,
    };
    Ok(first == Truth::Yes && second == Truth::Yes)
}
/// Scalar Elo specialization reuses the canonical native rating decoder.
/// No name directory or generic replay executor is needed for these leaves.
#[derive(Clone, Copy)]
pub(crate) struct EloSelection {
    first: NumericRange,
    second: Option<NumericRange>,
}
impl EloSelection {
    pub fn compile_validated(query: &Query) -> Option<Self> {
        if query.projection() != Projection::Ids {
            return None;
        }
        match query.expression() {
            Expr::All(v) if v.len() == 2 => Some(Self {
                first: NumericRange::from_atom(&v[0])?,
                second: Some(NumericRange::from_atom(&v[1])?),
            }),
            e => Some(Self {
                first: NumericRange::from_atom(e)?,
                second: None,
            }),
        }
    }
    #[inline]
    pub fn evaluate(self, row: impl RowFacts) -> chessdb::query::Result<bool> {
        if row.flags() & 8 != 0 {
            return Ok(false);
        }
        let (w, b) = row.rating_words();
        let test = |r: NumericRange| {
            let word = match r.side {
                chessdb::metadata::PlayerSide::White => w,
                chessdb::metadata::PlayerSide::Black => b,
            };
            r.evaluate_fact(crate::metadata_projection::elo(word))
        };
        let first = test(self.first)?;
        if first == Truth::No {
            return Ok(false);
        }
        let second = match self.second {
            Some(r) => test(r)?,
            None => Truth::Yes,
        };
        Ok(first == Truth::Yes && second == Truth::Yes)
    }
}
/// Native date selection: load only the packed field, and use the shared
/// single-validation calendar primitive. No metadata view or replay plan
/// is needed on this path. Boolean combinations remain reference fallback.
#[derive(Clone, Copy)]
pub(crate) struct DateSelection {
    range: CompiledDateRange,
    event: bool,
    negated: bool,
}
impl DateSelection {
    pub fn compile(query: &Query) -> chessdb::query::Result<Option<Self>> {
        chessdb::query::validate_capabilities(query, &MainlineCaps)?;
        Self::compile_validated(query)
    }
    pub(crate) fn compile_validated(query: &Query) -> chessdb::query::Result<Option<Self>> {
        if query.projection() != Projection::Ids {
            return Ok(None);
        }
        let (expr, negated) = match query.expression() {
            Expr::Not(expr) => (expr.as_ref(), true),
            expr => (expr, false),
        };
        let (range, event) = match expr {
            Expr::Atom(RecordAtom::Metadata(MetadataAtom::Date(r))) => (*r, false),
            Expr::Atom(RecordAtom::Metadata(MetadataAtom::EventDate(r))) => (*r, true),
            _ => return Ok(None),
        };
        Ok(Some(Self {
            range: CompiledDateRange::new(range)?,
            event,
            negated,
        }))
    }
    #[inline]
    pub fn evaluate(self, header: impl RowFacts) -> chessdb::query::Result<bool> {
        if header.flags() & 8 != 0 {
            return Ok(false);
        }
        self.evaluate_packed(self.packed_date(header))
    }
    pub(crate) fn is_event(self) -> bool {
        self.event
    }
    #[inline]
    pub(crate) fn packed_date(self, header: impl RowFacts) -> u32 {
        if self.event {
            header.dates().1
        } else {
            header.game_date()
        }
    }
    #[inline]
    pub(crate) fn evaluate_packed(self, raw: u32) -> chessdb::query::Result<bool> {
        let (y, m, d) = ((raw >> 9) as u16, ((raw >> 5) & 15) as u8, (raw & 31) as u8);
        let truth = self.range.evaluate_ymd(y, m, d)?;
        Ok((if self.negated { truth.negate() } else { truth }) == Truth::Yes)
    }
}
enum Specialization {
    Exact(ExactPosition),
    Date(DateSelection),
    Elo(NumericRange, Option<NumericRange>),
}
pub(crate) struct Plan {
    shared: ReplayPlan,
    specialization: Option<Specialization>,
    projection: Projection,
    exact_plies: bool,
}
pub(crate) fn compile(query: &Query) -> chessdb::query::Result<Plan> {
    // The canonical preflight checks EVERY leaf before a native choice.
    let shared = ReplayPlan::new(query, &MainlineCaps)?;
    let specialization = if let Some(date) = DateSelection::compile_validated(query)? {
        Some(Specialization::Date(date))
    } else if query.projection() == Projection::Ids {
        match query.expression() {
            Expr::Atom(RecordAtom::Exists(p))
                if p.window.scope() == VariationScope::Mainline
                    && p.window.first() == 1
                    && p.window.last() == u16::MAX
                    && p.window.length() == 1
                    && p.window.numbering() == MoveNumbering::Relative =>
            {
                match &p.expression {
                    Expr::Atom(BoardAtom::Exact(exact)) => {
                        Some(Specialization::Exact(exact.clone()))
                    }
                    _ => None,
                }
            }
            Expr::All(v) if v.len() == 2 => NumericRange::from_atom(&v[0])
                .zip(NumericRange::from_atom(&v[1]))
                .map(|(a, b)| Specialization::Elo(a, Some(b))),
            e => NumericRange::from_atom(e).map(|a| Specialization::Elo(a, None)),
        }
    } else {
        None
    };
    Ok(Plan {
        shared,
        specialization,
        projection: query.projection(),
        exact_plies: needs_exact_plies(query),
    })
}
impl Plan {
    pub fn needs_body(&self) -> bool {
        self.exact_plies
            || self.shared.needs_replay()
            || !self.shared.annotation_predicates().is_empty()
    }
    pub fn exact_target(&self) -> Option<&ExactPosition> {
        match &self.specialization {
            Some(Specialization::Exact(target)) => Some(target),
            _ => None,
        }
    }
    pub fn exact_probe(&self) -> Option<codec::reachability::Probe> {
        self.exact_target().map(codec::reachability::Probe::new)
    }
}
/// Explicit reference plan: does not compile any native specialization.
pub(crate) fn compile_reference(query: &Query) -> chessdb::query::Result<Plan> {
    Ok(Plan {
        shared: ReplayPlan::new(query, &MainlineCaps)?,
        specialization: None,
        projection: query.projection(),
        exact_plies: needs_exact_plies(query),
    })
}
pub(crate) struct Executor<'a> {
    plan: &'a Plan,
    state: ReplayState<'a>,
    codec: codec::Scratch,
    text: String,
    force_shared: bool,
    fused_experiment: bool,
    tree: crate::tree::TreeCursor,
    prefixes: Vec<Vec<chessdb::query::Persistence>>,
    annotation_scratch: crate::annotations::Scratch,
    annotation_predicates: Vec<&'a chessdb_exec::annotation::Compiled>,
    annotation_scans: Vec<chessdb_exec::annotation::Scan<'a>>,
    annotation_results: Vec<chessdb::query::Result<Truth>>,
}
pub(crate) const EXACT_PLIES: Field = Field::Number(NumberField::MainlinePlies);
/// Called only after whole-expression preflight has bounded the tree.
pub(crate) fn needs_exact_plies(query: &Query) -> bool {
    let mut found = false;
    let _ = query.expression().validate(|atom| {
        if let RecordAtom::Metadata(meta) = atom {
            found |= meta.fields().any(|f| f == EXACT_PLIES);
        }
        Ok(())
    });
    found
}
/// Count checked depth-zero moves, never the lossy index count or variation plies.
pub(crate) fn exact_mainline_plies<const SI5: bool>(
    bytes: &[u8],
    scratch: &mut codec::Scratch,
    chess960: bool,
    cancel: Cancellation<'_>,
) -> chessdb::query::Result<u32> {
    cancel.check()?;
    let mut count = 0;
    codec::scan_post_boards_variant::<SI5>(
        bytes,
        scratch,
        chess960,
        cancel.0.map(|f| f as &dyn Fn() -> bool),
        |event| {
            if let Event::Move { depth: 0, ply, .. } = event {
                count = ply;
            }
        },
    )
    .map_err(decode_error)?;
    cancel.check()?;
    Ok(count)
}
/// A fallible body fact adapted to ChessDB's Fact interface. Clear `reached`
/// immediately before the authoritative evaluator invocation; only then can
/// we restore the exact native error rather than a generic Undecodable.
pub(crate) struct ExactPlyView<'a, V, F> {
    header: &'a V,
    count: F,
    value: std::cell::OnceCell<chessdb::query::Result<u32>>,
    reached: std::cell::Cell<bool>,
}
impl<'a, V, F: Fn() -> chessdb::query::Result<u32>> ExactPlyView<'a, V, F> {
    pub(crate) fn new(header: &'a V, count: F) -> Self {
        Self {
            header,
            count,
            value: Default::default(),
            reached: Default::default(),
        }
    }
}
trait CountAware {
    fn reset_count_error(&self) {}
    fn remap<T>(&self, result: chessdb::query::Result<T>) -> chessdb::query::Result<T> {
        result
    }
}
impl CountAware for HeaderView<'_> {}
impl CountAware for HeaderView5<'_> {}
impl<V, F> CountAware for ExactPlyView<'_, V, F> {
    fn reset_count_error(&self) {
        self.reached.set(false);
    }
    fn remap<T>(&self, result: chessdb::query::Result<T>) -> chessdb::query::Result<T> {
        if result.is_err()
            && self.reached.get()
            && let Some(Err(e)) = self.value.get()
        {
            return Err(e.clone());
        }
        result
    }
}
impl<V: MetadataView, F: Fn() -> chessdb::query::Result<u32>> MetadataView
    for ExactPlyView<'_, V, F>
{
    fn text(&self, f: TextField) -> Fact<&str> {
        self.header.text(f)
    }
    fn number(&self, f: NumberField) -> Fact<u32> {
        if f != NumberField::MainlinePlies {
            return self.header.number(f);
        }
        self.reached.set(true);
        match self.value.get_or_init(&self.count) {
            Ok(v) => Fact::Value(*v),
            Err(_) => Fact::Undecodable,
        }
    }
    fn date(&self) -> Fact<chessdb::metadata::PartialDate> {
        self.header.date()
    }
    fn event_date(&self) -> Fact<chessdb::metadata::PartialDate> {
        self.header.event_date()
    }
    fn score(&self) -> Fact<chessdb::metadata::Score> {
        self.header.score()
    }
    fn eco_code(&self) -> Fact<chessdb::metadata::EcoCode> {
        self.header.eco_code()
    }
    fn rating(
        &self,
        s: chessdb::metadata::PlayerSide,
        k: chessdb::metadata::RatingKind,
    ) -> Fact<u32> {
        self.header.rating(s, k)
    }
    fn reported_count(&self, unit: CountUnit) -> Fact<chessdb::metadata::ReportedCount> {
        self.header.reported_count(unit)
    }
}
impl<V: MetadataView, F: Fn() -> chessdb::query::Result<u32>> chessdb_exec::query::EvaluationView
    for ExactPlyView<'_, V, F>
{
}
/// One body read, either from the count leaf or ordinary checked replay.
struct Body<'b, F> {
    load: std::cell::RefCell<Option<F>>,
    value: std::cell::OnceCell<chessdb::query::Result<&'b [u8]>>,
}
impl<'b, F: FnOnce() -> chessdb::query::Result<&'b [u8]>> Body<'b, F> {
    fn new(load: F) -> Self {
        Self {
            load: std::cell::RefCell::new(Some(load)),
            value: Default::default(),
        }
    }
    fn get(&self) -> chessdb::query::Result<&'b [u8]> {
        self.value
            .get_or_init(|| {
                (self
                    .load
                    .borrow_mut()
                    .take()
                    .expect("body loader called once"))()
            })
            .clone()
    }
}
/// Metadata selection (including opening filters): exact evaluation, not
/// the conservative early decisions used by the replay executor.
pub(crate) fn evaluate_exact_metadata<V: MetadataView>(
    plan: &chessdb_exec::query::CompiledMetadata,
    header: &V,
    text: &mut String,
    count: impl FnMut() -> chessdb::query::Result<u32>,
) -> chessdb::query::Result<Truth> {
    let count = std::cell::RefCell::new(count);
    let view = ExactPlyView::new(header, || count.borrow_mut()());
    view.remap(plan.evaluate(&view, text))
}
impl chessdb_exec::query::EvaluationView for HeaderView<'_> {}
impl chessdb_exec::query::EvaluationView for HeaderView5<'_> {}
struct AnnotationView<'a, V> {
    header: &'a V,
    predicates: &'a [&'a chessdb_exec::annotation::Compiled],
    results: &'a [chessdb::query::Result<Truth>],
}
impl<V: MetadataView> MetadataView for AnnotationView<'_, V> {
    fn text(&self, f: TextField) -> Fact<&str> {
        self.header.text(f)
    }
    fn number(&self, f: NumberField) -> Fact<u32> {
        self.header.number(f)
    }
    fn date(&self) -> Fact<chessdb::metadata::PartialDate> {
        MetadataView::date(self.header)
    }
    fn event_date(&self) -> Fact<chessdb::metadata::PartialDate> {
        MetadataView::event_date(self.header)
    }
    fn score(&self) -> Fact<chessdb::metadata::Score> {
        self.header.score()
    }
    fn eco_code(&self) -> Fact<chessdb::metadata::EcoCode> {
        self.header.eco_code()
    }
    fn rating(
        &self,
        side: chessdb::metadata::PlayerSide,
        kind: chessdb::metadata::RatingKind,
    ) -> Fact<u32> {
        self.header.rating(side, kind)
    }
    fn reported_count(&self, unit: CountUnit) -> Fact<chessdb::metadata::ReportedCount> {
        self.header.reported_count(unit)
    }
}
impl<V: MetadataView> chessdb_exec::query::EvaluationView for AnnotationView<'_, V> {
    fn annotation(
        &self,
        p: &chessdb_exec::annotation::Compiled,
        _: &mut String,
    ) -> chessdb::query::Result<Truth> {
        let i = self
            .predicates
            .iter()
            .position(|x| std::ptr::eq(*x, p))
            .ok_or(QueryError::Backend("SCID annotation plan"))?;
        self.results[i].clone()
    }
}
fn decode_error(e: codec::Error) -> QueryError {
    match e {
        codec::Error::ResourceLimit => QueryError::ResourceLimit,
        codec::Error::Cancelled => QueryError::Cancelled,
        codec::Error::UnsupportedVariant => QueryError::Unsupported("SCID variant"),
        _ => QueryError::Undecodable("SCID record"),
    }
}
impl<'a> Executor<'a> {
    pub fn new(plan: &'a Plan) -> Self {
        Self {
            plan,
            state: plan.shared.state(),
            codec: codec::Scratch::default(),
            text: String::new(),
            force_shared: false,
            fused_experiment: false,
            tree: crate::tree::TreeCursor::default(),
            prefixes: Vec::new(),
            annotation_scratch: Default::default(),
            annotation_predicates: plan.shared.annotation_predicates(),
            annotation_scans: Vec::new(),
            annotation_results: Vec::new(),
        }
    }
    pub fn shared(plan: &'a Plan) -> Self {
        let mut e = Self::new(plan);
        e.force_shared = true;
        e
    }
    /// Research-only: compare one-pass mainline membership against existing
    /// two-pass execution. Do not enable automatically before qualification.
    pub fn fused(plan: &'a Plan) -> Self {
        let mut e = Self::new(plan);
        e.fused_experiment = true;
        e
    }
    /// Borrow body lazily: header-only decisions never request game data.
    pub fn matches<'b>(
        &mut self,
        id: GameId,
        header: IndexRecord<'_>,
        names: &Names,
        body: impl FnOnce() -> chessdb::query::Result<&'b [u8]>,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<bool> {
        Ok(self.evaluate(id, header, names, body, cancel)?.0)
    }
    /// Borrow the canonical shared witnesses directly until the next call.
    pub fn evaluate<'b>(
        &mut self,
        id: GameId,
        header: IndexRecord<'_>,
        names: &Names,
        body: impl FnOnce() -> chessdb::query::Result<&'b [u8]>,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<(bool, &[chessdb::query::Witness])> {
        cancel.check()?;
        if !self.force_shared
            && let Some(Specialization::Date(date)) = self.plan.specialization
        {
            return Ok((date.evaluate(header)?, &[]));
        }
        let view = HeaderView::new(header, names);
        if !StateSelection::Active.accepts(view.state()) {
            return Ok((false, &[]));
        }
        if self.plan.exact_plies {
            return self.evaluate_exact::<false, _>(
                id,
                &view,
                names.encoding(),
                false,
                body,
                cancel,
            );
        }
        if !self.force_shared {
            match &self.plan.specialization {
                Some(Specialization::Exact(exact)) => {
                    let result =
                        native_exact_cancelable(header, body()?, exact, &mut self.codec, cancel)?;
                    cancel.check()?;
                    return Ok((result, &[]));
                }
                Some(Specialization::Elo(a, b)) => {
                    return Ok((evaluate_elo(*a, *b, &view)?, &[]));
                }
                Some(Specialization::Date(_)) | None => {}
            }
            if let Some(kernel) = self.plan.shared.mainline_kernel() {
                return self.run_mainline_kernel::<false>(kernel, body()?, false, cancel);
            }
            if let Some(kernel) = self.plan.shared.residual_mainline_kernel() {
                match self
                    .plan
                    .shared
                    .evaluate_metadata_prefix(&view, &mut self.text)?
                {
                    Truth::No => return Ok((false, &[])),
                    Truth::Yes => {
                        return self.run_mainline_kernel::<false>(kernel, body()?, false, cancel);
                    }
                    Truth::Unknown => {}
                }
            }
        }
        self.evaluate_shared::<false, _>(id, &view, names.encoding(), false, body, cancel)
    }

    /// SI5 uses the same shared replay/annotation state, with the native
    /// variant bit and statically specialized physical decoder. The
    /// same checked query-shape specializations retain shared fallback.
    pub fn evaluate5<'b>(
        &mut self,
        id: GameId,
        view: &HeaderView5<'_>,
        encoding: codec::TextEncoding,
        body: impl FnOnce() -> chessdb::query::Result<&'b [u8]>,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<(bool, &[chessdb::query::Witness])> {
        cancel.check()?;
        if !StateSelection::Active.accepts(view.state()) {
            return Ok((false, &[]));
        }
        if self.plan.exact_plies {
            return self.evaluate_exact::<true, _>(
                id,
                view,
                encoding,
                view.row().chess960(),
                body,
                cancel,
            );
        }
        if !self.force_shared {
            match &self.plan.specialization {
                Some(Specialization::Date(date)) => return Ok((date.evaluate(view.row())?, &[])),
                Some(Specialization::Exact(exact)) => {
                    let result = native_exact_variant::<true>(
                        body()?,
                        view.row().chess960(),
                        exact,
                        &mut self.codec,
                        cancel,
                    )?;
                    cancel.check()?;
                    return Ok((result, &[]));
                }
                Some(Specialization::Elo(a, b)) => {
                    return Ok((evaluate_elo(*a, *b, view)?, &[]));
                }
                None => {}
            }
            if let Some(kernel) = self.plan.shared.mainline_kernel() {
                return self.run_mainline_kernel::<true>(
                    kernel,
                    body()?,
                    view.row().chess960(),
                    cancel,
                );
            }
            if let Some(kernel) = self.plan.shared.residual_mainline_kernel() {
                match self
                    .plan
                    .shared
                    .evaluate_metadata_prefix(view, &mut self.text)?
                {
                    Truth::No => return Ok((false, &[])),
                    Truth::Yes => {
                        return self.run_mainline_kernel::<true>(
                            kernel,
                            body()?,
                            view.row().chess960(),
                            cancel,
                        );
                    }
                    Truth::Unknown => {}
                }
            }
        }
        self.evaluate_shared::<true, _>(id, view, encoding, view.row().chess960(), body, cancel)
    }

    fn evaluate_exact<'b, const SI5: bool, V: chessdb_exec::query::EvaluationView>(
        &mut self,
        id: GameId,
        view: &V,
        encoding: codec::TextEncoding,
        chess960: bool,
        body: impl FnOnce() -> chessdb::query::Result<&'b [u8]>,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<(bool, &[chessdb::query::Witness])> {
        let bytes = Body::new(body);
        let count_scratch = std::cell::RefCell::new(codec::Scratch::default());
        let counted = ExactPlyView::new(view, || {
            exact_mainline_plies::<SI5>(
                bytes.get()?,
                &mut count_scratch.borrow_mut(),
                chess960,
                cancel,
            )
        });
        self.evaluate_shared::<SI5, _>(id, &counted, encoding, chess960, || bytes.get(), cancel)
    }
    fn run_mainline_kernel<const SI5: bool>(
        &mut self,
        kernel: MainlineKernel<'_>,
        body: &[u8],
        chess960: bool,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<(bool, &[chessdb::query::Witness])> {
        let mut state = None;
        match kernel {
            MainlineKernel::Material(material) => {
                codec::scan_post_boards_events_variant::<SI5>(
                    body,
                    &mut self.codec,
                    chess960,
                    cancel.0.map(|f| f as &dyn Fn() -> bool),
                    |event| match event {
                        Event::Start { board, .. } => {
                            let mut st = MainlineKernelState::Material(material.state(board));
                            st.observe_board(board, 0);
                            state = Some(st);
                        }
                        Event::Move {
                            ply,
                            depth: 0,
                            board,
                            facts,
                            ..
                        } => {
                            if let Some(st) = &mut state
                                && !st.done()
                            {
                                st.advance_event(facts);
                                st.observe_board(board, ply);
                            }
                        }
                        _ => {}
                    },
                )
                .map_err(decode_error)?;
            }
            other => {
                codec::scan_post_boards_events_variant::<SI5>(
                    body,
                    &mut self.codec,
                    chess960,
                    cancel.0.map(|f| f as &dyn Fn() -> bool),
                    |event| match event {
                        Event::Start { board, .. } => {
                            let mut st = other.state(board);
                            st.observe_board(board, 0);
                            state = Some(st);
                        }
                        Event::Move {
                            ply,
                            depth: 0,
                            board,
                            facts,
                            ..
                        } => {
                            if let Some(st) = &mut state
                                && !st.done()
                            {
                                st.advance_event(facts);
                                st.observe_board(board, ply);
                            }
                        }
                        _ => {}
                    },
                )
                .map_err(decode_error)?;
            }
        }
        cancel.check()?;
        Ok((
            state.ok_or(QueryError::Undecodable("SCID start"))?.found(),
            &[],
        ))
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_shared<'b, const SI5: bool, V: chessdb_exec::query::EvaluationView + CountAware>(
        &mut self,
        id: GameId,
        view: &V,
        encoding: codec::TextEncoding,
        chess960: bool,
        body: impl FnOnce() -> chessdb::query::Result<&'b [u8]>,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<(bool, &[chessdb::query::Witness])> {
        if let Some(result) = self.plan.shared.header_decision(view, &mut self.text)
            && (!result
                || self.plan.projection == Projection::Ids
                || !self.plan.shared.needs_replay())
        {
            return Ok((result, &[]));
        }
        let needs_body = self.plan.shared.needs_replay() || !self.annotation_predicates.is_empty();
        let bytes = if needs_body { body()? } else { &[] };
        self.annotation_results.clear();
        if self.fused_experiment
            && self.plan.projection == Projection::Ids
            && self.plan.shared.needs_replay()
            && !self.plan.shared.needs_variations()
            && !self.annotation_predicates.is_empty()
        {
            self.state.reset();
            let mut labels = None;
            let mut done = false;
            let mut replay_error = None;
            let state = &mut self.state;
            let result = self.annotation_scratch.scan_variant_with_physical::<SI5>(
                bytes,
                encoding,
                chess960,
                &self.annotation_predicates,
                &mut self.annotation_scans,
                &mut self.annotation_results,
                cancel,
                |event| {
                    if done || replay_error.is_some() {
                        return;
                    }
                    let r = (|| -> chessdb::query::Result<()> {
                        cancel.check()?;
                        match *event {
                            Event::Start { board, .. } => labels = Some(MoveLabels::new(board)),
                            Event::Move {
                                word,
                                ply,
                                depth: 0,
                                before,
                                ..
                            } => {
                                let labels = labels.ok_or(QueryError::Undecodable("SCID start"))?;
                                state.observe_native(
                                    before,
                                    labels,
                                    OccurrenceRef {
                                        game: id,
                                        variation: &[],
                                        ply: ply - 1,
                                        next: Some(word.word()),
                                    },
                                )?;
                                done = state.line_exhausted(labels, ply, false);
                            }
                            Event::CommentBytes { board, ply, .. } => {
                                state.observe_native(
                                    board,
                                    labels.ok_or(QueryError::Undecodable("SCID start"))?,
                                    OccurrenceRef {
                                        game: id,
                                        variation: &[],
                                        ply,
                                        next: None,
                                    },
                                )?;
                            }
                            _ => {}
                        }
                        Ok(())
                    })();
                    if let Err(e) = r {
                        replay_error = Some(e);
                    }
                },
            );
            cancel.check()?;
            // On any physical/annotation/replay error, fall back to the
            // original two-pass route, preserving short-circuit/error order.
            if result.is_ok() && replay_error.is_none() {
                let annotated = AnnotationView {
                    header: view,
                    predicates: &self.annotation_predicates,
                    results: &self.annotation_results,
                };
                if let Some(result) =
                    self.plan
                        .shared
                        .annotation_decision(&annotated, &mut self.text, 0)
                {
                    return Ok((result, &[]));
                }
                view.reset_count_error();
                let (truth, witnesses) =
                    view.remap(self.state.finish(&annotated, &mut self.text))?;
                return Ok((truth == Truth::Yes, witnesses));
            }
            self.annotation_results.clear();
        }
        if !self.annotation_predicates.is_empty() {
            if let Err(e) = self.annotation_scratch.scan_variant_with_physical::<SI5>(
                bytes,
                encoding,
                chess960,
                &self.annotation_predicates,
                &mut self.annotation_scans,
                &mut self.annotation_results,
                cancel,
                |_| {},
            ) {
                if e == QueryError::Cancelled || e == QueryError::ResourceLimit {
                    return Err(e);
                }
                self.annotation_results
                    .resize(self.annotation_predicates.len(), Err(e));
            }
            let annotated = AnnotationView {
                header: view,
                predicates: &self.annotation_predicates,
                results: &self.annotation_results,
            };
            if let Some(result) =
                self.plan
                    .shared
                    .annotation_decision(&annotated, &mut self.text, 0)
                && (!result
                    || self.plan.projection == Projection::Ids
                    || !self.plan.shared.needs_replay())
            {
                return Ok((result, &[]));
            }
        }
        self.state.reset();
        if self.plan.shared.needs_variations() {
            self.replay_tree::<SI5>(id, bytes, chess960, cancel)?;
        } else if self.plan.shared.needs_replay() {
            let mut labels = None;
            let mut failure = None;
            let mut done = false;
            let needs_checkers = self.plan.shared.needs_checkers();
            if self.plan.projection == Projection::Ids
                && !self.plan.shared.is_terminal()
                && !needs_checkers
            {
                codec::scan_post_boards_events_variant::<SI5>(
                    bytes,
                    &mut self.codec,
                    chess960,
                    cancel.0.map(|f| f as &dyn Fn() -> bool),
                    |event| {
                        if failure.is_some() || done {
                            return;
                        }
                        let res = (|| -> chessdb::query::Result<()> {
                            cancel.check()?;
                            match event {
                                Event::Start { board, .. } => {
                                    let l = MoveLabels::new(board);
                                    labels = Some(l);
                                    done = self
                                        .state
                                        .observe_mainline_id_board_and_stop(board, l, id, 0)?;
                                }
                                Event::Move {
                                    ply,
                                    depth: 0,
                                    board,
                                    facts,
                                    ..
                                } => {
                                    let l = labels.ok_or(QueryError::Undecodable("SCID start"))?;
                                    self.state.advance_event(facts);
                                    done = self
                                        .state
                                        .observe_mainline_id_board_and_stop(board, l, id, ply)?;
                                }
                                _ => {}
                            }
                            Ok(())
                        })();
                        if let Err(e) = res {
                            failure = Some(e);
                        }
                    },
                )
                .map_err(decode_error)?;
            } else {
                codec::scan_query_boards_variant::<SI5>(
                    bytes,
                    &mut self.codec,
                    chess960,
                    needs_checkers,
                    cancel.0.map(|f| f as &dyn Fn() -> bool),
                    |event| {
                        if failure.is_some() || done {
                            return;
                        }
                        let res = (|| -> chessdb::query::Result<()> {
                            cancel.check()?;
                            match event {
                                Event::Start { board, .. } => {
                                    labels = Some(MoveLabels::new(board));
                                }
                                Event::Move {
                                    word,
                                    ply,
                                    depth: 0,
                                    before,
                                    ..
                                } => {
                                    let labels =
                                        labels.ok_or(QueryError::Undecodable("SCID start"))?;
                                    self.state.observe_native(
                                        before,
                                        labels,
                                        OccurrenceRef {
                                            game: id,
                                            variation: &[],
                                            ply: ply - 1,
                                            next: Some(word.word()),
                                        },
                                    )?;
                                    done = self.state.line_exhausted(labels, ply, false);
                                }
                                Event::CommentBytes { board, ply, .. } => {
                                    self.state.observe_native(
                                        board,
                                        labels.ok_or(QueryError::Undecodable("SCID start"))?,
                                        OccurrenceRef {
                                            game: id,
                                            variation: &[],
                                            ply,
                                            next: None,
                                        },
                                    )?;
                                }
                                _ => {}
                            }
                            Ok(())
                        })();
                        if let Err(e) = res {
                            failure = Some(e);
                        }
                    },
                )
                .map_err(decode_error)?;
            }
            cancel.check()?;
            if let Some(e) = failure {
                return Err(e);
            }
        }
        if self.annotation_predicates.is_empty() {
            view.reset_count_error();
            let (truth, witnesses) = view.remap(self.state.finish(view, &mut self.text))?;
            Ok((truth == Truth::Yes, witnesses))
        } else {
            let annotated = AnnotationView {
                header: view,
                predicates: &self.annotation_predicates,
                results: &self.annotation_results,
            };
            view.reset_count_error();
            let (truth, witnesses) = view.remap(self.state.finish(&annotated, &mut self.text))?;
            Ok((truth == Truth::Yes, witnesses))
        }
    }
    /// SCID emits alternatives inline after the replaced move. At entry,
    /// ReplayState still holds the prefix at the pre-move anchor. Save it,
    /// reuse it for the branch root, and restore on exit. Record-level
    /// existential results intentionally survive all sibling transitions.
    fn replay_tree<const SI5: bool>(
        &mut self,
        id: GameId,
        body: &[u8],
        chess960: bool,
        cancel: Cancellation<'_>,
    ) -> chessdb::query::Result<()> {
        self.tree.reset();
        let mut labels = None;
        let mut failure = None;
        let needs_checkers = self.plan.shared.needs_checkers();
        codec::scan_query_boards_variant::<SI5>(
            body,
            &mut self.codec,
            chess960,
            needs_checkers,
            cancel.0.map(|f| f as &dyn Fn() -> bool),
            |event| {
                if failure.is_some() {
                    return;
                }
                let result = (|| -> chessdb::query::Result<()> {
                    cancel.check()?;
                    match event {
                        Event::Start { board, .. } => labels = Some(MoveLabels::new(board)),
                        Event::Move {
                            word, ply, before, ..
                        } => {
                            let endpoint = OccurrenceRef {
                                game: id,
                                variation: self.tree.path(),
                                ply: ply - 1,
                                next: Some(word.word()),
                            };
                            if self.tree.at_root() {
                                self.state.branch_root(endpoint)?;
                            } else {
                                self.state.observe_native(
                                    before,
                                    labels.ok_or(QueryError::Undecodable("SCID start"))?,
                                    endpoint,
                                )?;
                            }
                            self.tree.played(ply)?;
                        }
                        Event::VariationStart { ply, .. } => {
                            let depth = self.tree.depth();
                            if self.prefixes.len() == depth {
                                self.prefixes
                                    .try_reserve(1)
                                    .map_err(|_| QueryError::ResourceLimit)?;
                                self.prefixes.push(Vec::new());
                            }
                            self.state.save_prefix(&mut self.prefixes[depth]);
                            self.tree.enter(ply)?;
                        }
                        Event::VariationEnd { board, ply } => {
                            let endpoint = OccurrenceRef {
                                game: id,
                                variation: self.tree.path(),
                                ply,
                                next: None,
                            };
                            if self.tree.at_root() {
                                self.state.branch_root(endpoint)?;
                            } else {
                                self.state.observe_native(
                                    board,
                                    labels.ok_or(QueryError::Undecodable("SCID start"))?,
                                    endpoint,
                                )?;
                            }
                            self.tree.leave(ply)?;
                            self.state
                                .restore_prefix(&self.prefixes[self.tree.depth()])?;
                        }
                        Event::CommentBytes { board, ply, .. } => {
                            self.state.observe_native(
                                board,
                                labels.ok_or(QueryError::Undecodable("SCID start"))?,
                                OccurrenceRef {
                                    game: id,
                                    variation: &[],
                                    ply,
                                    next: None,
                                },
                            )?;
                        }
                        _ => {}
                    }
                    Ok(())
                })();
                if let Err(e) = result {
                    failure = Some(e);
                }
            },
        )
        .map_err(decode_error)?;
        cancel.check()?;
        if let Some(e) = failure {
            return Err(e);
        }
        Ok(())
    }
}

/// Benchmark-only native traversal specialization; exact identity still
/// uses ChessDB. Equivalent to a single unbounded mainline existential.
pub(crate) fn native_exact(
    header: IndexRecord<'_>,
    bytes: &[u8],
    target: &chessdb::query::ExactPosition,
    scratch: &mut codec::Scratch,
) -> chessdb::query::Result<bool> {
    native_exact_cancelable(header, bytes, target, scratch, Cancellation::default())
}
fn native_exact_cancelable(
    header: IndexRecord<'_>,
    bytes: &[u8],
    target: &chessdb::query::ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> chessdb::query::Result<bool> {
    if header.flags() & 8 != 0 {
        return Ok(false);
    }
    native_exact_variant::<false>(bytes, false, target, scratch, cancel)
}
fn native_exact_variant<const SI5: bool>(
    bytes: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> chessdb::query::Result<bool> {
    let mut found = false;
    codec::scan_post_boards_variant::<SI5>(
        bytes,
        scratch,
        chess960,
        cancel.0.map(|f| f as &dyn Fn() -> bool),
        |event| {
            if !found {
                match event {
                    Event::Start { board, .. }
                    | Event::Move {
                        depth: 0, board, ..
                    } => found = target.holds(board),
                    _ => {}
                }
            }
        },
    )
    .map_err(decode_error)?;
    Ok(found)
}
/// For a previously fully validated immutable record only. Exact
/// membership does not require decoding any continuation after the hit.
pub(crate) fn native_exact_certified(
    bytes: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> chessdb::query::Result<bool> {
    native_exact_certified_variant::<false>(bytes, false, target, scratch, cancel)
}
pub(crate) fn native_exact_certified_variant<const SI5: bool>(
    bytes: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> chessdb::query::Result<bool> {
    let mut found = false;
    codec::scan_post_boards_prefix_variant::<SI5>(
        bytes,
        scratch,
        chess960,
        cancel.0.map(|f| f as &dyn Fn() -> bool),
        |event| {
            match event {
                Event::Start { board, .. }
                | Event::Move {
                    depth: 0, board, ..
                } => found = target.holds(board),
                _ => {}
            }
            found
        },
    )
    .map_err(decode_error)?;
    cancel.check()?;
    Ok(found)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Index;
    use chessdb::{
        MoveNumbering,
        query::{ExactPosition, Expr, PositionSearch, Window},
    };
    fn header() -> Vec<u8> {
        let mut b = vec![0; 229];
        b[..8].copy_from_slice(b"Scid.si\0");
        b[8..10].copy_from_slice(&400u16.to_be_bytes());
        b[16] = 1;
        b
    }
    fn exact(b: &Board, scope: VariationScope, first: u16, last: u16, length: u16) -> Query {
        Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(BoardAtom::Exact(ExactPosition::from_board(b))),
                Window::new(first, last, length, MoveNumbering::Relative, scope).unwrap(),
            )
            .unwrap(),
        )))
    }
    #[test]
    fn exact_plies_lazy_single_load_and_error_order() {
        use chessdb::annotation::{Criterion, Predicate, Scope};
        use std::cell::Cell;
        let raw = header();
        let idx = Index::parse(&raw).unwrap();
        let h = idx.view(0).unwrap();
        let names = Names::default();
        let count = Expr::atom(RecordAtom::Metadata(MetadataAtom::Number {
            field: NumberField::MainlinePlies,
            min: Some(1),
            max: Some(1),
        }));
        let presence = Expr::atom(RecordAtom::Metadata(MetadataAtom::Present(EXACT_PLIES)));
        let ann = Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::MainlineMove,
            Criterion::Symbol(1),
        )));
        let annotated = b"\0\0\xcf\x0b\x01\x0f";
        for (expr, expected, loads) in [
            (Expr::True.or(count.clone()), true, 0),
            (Expr::False.and(count.clone()), false, 0),
            (count.clone().and(presence.clone()), true, 1),
            (count.clone().and(ann.clone()), true, 1),
            (ann.clone().and(count.clone()), true, 1),
            (count.clone().negate().or(ann.clone()), true, 1),
            (ann.clone().negate().and(count.clone()), false, 1),
        ] {
            let plan = compile(&Query::new(expr)).unwrap();
            let n = Cell::new(0);
            let found = Executor::new(&plan)
                .matches(
                    GameId(0),
                    h,
                    &names,
                    || {
                        n.set(n.get() + 1);
                        Ok(annotated)
                    },
                    Cancellation::default(),
                )
                .unwrap();
            assert_eq!(found, expected);
            assert_eq!(n.get(), loads);
        }
        let read_error = QueryError::Backend("source failure");
        let plan = compile(&Query::new(count.clone())).unwrap();
        assert_eq!(
            Executor::new(&plan)
                .matches(
                    GameId(0),
                    h,
                    &names,
                    || Err(read_error.clone()),
                    Cancellation::default()
                )
                .unwrap_err(),
            read_error
        );
        let plan = compile(&Query::new(Expr::False.and(count.clone()))).unwrap();
        assert!(
            !Executor::new(&plan)
                .matches(
                    GameId(0),
                    h,
                    &names,
                    || panic!("short circuit touched body"),
                    Cancellation::default()
                )
                .unwrap()
        );
        let plan = compile(&Query::new(count.and(Expr::False))).unwrap();
        assert!(matches!(
            Executor::new(&plan).matches(
                GameId(0),
                h,
                &names,
                || Ok(&annotated[..annotated.len() - 1]),
                Cancellation::default()
            ),
            Err(QueryError::Undecodable(_))
        ));
        // Existing header-only query must not activate the body loader.
        let plan = compile(&Query::new(Expr::atom(RecordAtom::Metadata(
            MetadataAtom::Missing(Field::Date),
        ))))
        .unwrap();
        assert!(!plan.needs_body());
        assert!(
            Executor::new(&plan)
                .matches(
                    GameId(0),
                    h,
                    &names,
                    || panic!("header-only touched body"),
                    Cancellation::default()
                )
                .unwrap()
        );
    }

    #[test]
    fn shared_initial_terminal_and_variation_exclusion() {
        let hdr = header();
        let idx = Index::parse(&hdr).unwrap();
        let h = idx.view(0).unwrap();
        let bytes = [0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15];
        let names = Names::default();
        for (fen, expected) in [
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                true,
            ),
            (
                "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2",
                true,
            ),
            (
                "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
                false,
            ),
        ] {
            let b = gigachess::fen::parse_fen(fen).unwrap();
            let q = exact(&b, VariationScope::Mainline, 1, u16::MAX, 1);
            let plan = compile(&q).unwrap();
            let mut executor = Executor::shared(&plan);
            assert_eq!(
                executor
                    .matches(GameId(0), h, &names, || Ok(&bytes), Cancellation::default())
                    .unwrap(),
                expected
            );
            assert_eq!(
                native_exact(
                    h,
                    &bytes,
                    &ExactPosition::from_board(&b),
                    &mut codec::Scratch::default()
                )
                .unwrap(),
                expected
            );
        }
        assert!(
            compile(&exact(
                &Board::startpos(),
                VariationScope::AllVariations,
                1,
                100,
                1
            ))
            .is_ok()
        );
    }
    #[test]
    fn branch_membership_and_persistence_never_leak_across_siblings() {
        let hdr = header();
        let idx = Index::parse(&hdr).unwrap();
        let h = idx.view(0).unwrap();
        // e4 (d4 d5) (c4 c5) e5. Each complete path has three endpoints.
        let bytes = [0, 0, 0xcf, 13, 0xbf, 0xbf, 14, 13, 0xaf, 0xaf, 14, 0xcf, 15];
        let names = Names::default();
        let d4 =
            gigachess::fen::parse_fen("rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1")
                .unwrap();
        let q = exact(&d4, VariationScope::AllVariations, 1, 100, 1);
        let plan = compile(&q).unwrap();
        assert!(
            Executor::new(&plan)
                .matches(GameId(0), h, &names, || Ok(&bytes), Cancellation::default())
                .unwrap()
        );
        for (length, yes) in [(3, true), (4, false)] {
            let q = Query::new(Expr::atom(RecordAtom::Exists(
                PositionSearch::new(
                    Expr::atom(BoardAtom::RoleCount {
                        color: gigachess::Color::White,
                        role: gigachess::Role::Queen,
                        min: 1,
                        max: 1,
                    }),
                    Window::new(
                        1,
                        100,
                        length,
                        MoveNumbering::Relative,
                        VariationScope::AllVariations,
                    )
                    .unwrap(),
                )
                .unwrap(),
            )));
            let plan = compile(&q).unwrap();
            assert_eq!(
                Executor::new(&plan)
                    .matches(GameId(0), h, &names, || Ok(&bytes), Cancellation::default())
                    .unwrap(),
                yes
            );
        }
    }
    #[test]
    fn fused_membership_preserves_short_circuit_and_error_order() {
        use chessdb::annotation::{Criterion, Kind, Predicate, Scope};
        let hdr = header();
        let idx = Index::parse(&hdr).unwrap();
        let h = idx.view(0).unwrap();
        let names = Names::default();
        let ann = Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Kind(Kind::Text),
        )));
        let pos = exact(&Board::startpos(), VariationScope::Mainline, 1, u16::MAX, 1)
            .expression()
            .clone();
        for expression in [
            ann.clone().and(pos.clone()),
            ann.clone().or(pos.clone()),
            ann.clone().negate().and(pos.clone()),
            pos.clone().or(ann.clone()),
            pos.clone().and(ann.clone()),
        ] {
            let plan = compile(&Query::new(expression)).unwrap();
            let mut a = Executor::new(&plan);
            let mut b = Executor::fused(&plan);
            for bytes in [
                &[0, 0, 15][..],
                &[0, 0, 0xcf, 12, 15, b'x', 0],
                &[0, 0, 0xcf, 12, 15, b'x'],
                &[0, 0, 0xcf, 13, 0xbf, 14, 15, b'x', 0],
                &[0, 0, 0xcf],
                &[0, 0, 0xcf, 15],
            ] {
                let x = a.matches(GameId(0), h, &names, || Ok(bytes), Cancellation::default());
                let y = b.matches(GameId(0), h, &names, || Ok(bytes), Cancellation::default());
                assert_eq!(x, y, "{bytes:?}");
            }
        }
    }
    #[test]
    fn numeric_specialization_retains_error_and_missing_short_circuit() {
        let names = Names::default();
        let atom = |side| {
            Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
                side,
                kind: chessdb::metadata::RatingKind::ELO,
                min: Some(2000),
                max: None,
            }))
        };
        let q = Query::new(
            atom(chessdb::metadata::PlayerSide::White)
                .and(atom(chessdb::metadata::PlayerSide::Black)),
        );
        let plan = compile(&q).unwrap();
        let mut shared = Executor::shared(&plan);
        let mut auto = Executor::new(&plan);
        for w in [0u16, 1500, 2000, 4000, 4001, 0x1000 | 2400, 0x7000 | 2400] {
            for b in [0u16, 1500, 2000, 4000, 4001, 0x1000 | 2400, 0x7000 | 2400] {
                let mut raw = header();
                raw[182 + 29..182 + 31].copy_from_slice(&w.to_be_bytes());
                raw[182 + 31..182 + 33].copy_from_slice(&b.to_be_bytes());
                let index = Index::parse(&raw).unwrap();
                let header = index.view(0).unwrap();
                let a = auto.matches(
                    GameId(0),
                    header,
                    &names,
                    || panic!("metadata touched body"),
                    Cancellation::default(),
                );
                let b = shared.matches(
                    GameId(0),
                    header,
                    &names,
                    || panic!("metadata touched body"),
                    Cancellation::default(),
                );
                assert_eq!(a, b);
            }
        }
    }
    #[test]
    fn shared_material_transition_specialization_parity() {
        use chessdb::material::{Count, MaterialCondition};
        let hdr = header();
        let idx = Index::parse(&hdr).unwrap();
        let h = idx.view(0).unwrap();
        let names = Names::default();
        let bytes = [0, 0, 0xcf, 13, 0xbf, 0xbf, 14, 0xcf, 15];
        for n in [0, 1] {
            for length in [1, 2, 3, 4] {
                let mut material = MaterialCondition::default();
                material.white.queens = Some(Count::exactly(n));
                let q = Query::new(Expr::atom(RecordAtom::Exists(
                    PositionSearch::new(
                        Expr::atom(BoardAtom::Material(material)),
                        Window::new(
                            1,
                            100,
                            length,
                            MoveNumbering::Relative,
                            VariationScope::Mainline,
                        )
                        .unwrap(),
                    )
                    .unwrap(),
                )));
                let plan = compile(&q).unwrap();
                let a = Executor::new(&plan)
                    .matches(GameId(0), h, &names, || Ok(&bytes), Cancellation::default())
                    .unwrap();
                let b = Executor::shared(&plan)
                    .matches(GameId(0), h, &names, || Ok(&bytes), Cancellation::default())
                    .unwrap();
                assert_eq!(a, b);
                assert_eq!(a, n == 1 && length <= 3);
            }
        }
    }
    #[test]
    fn native_annotation_scope_and_malformed_fail_closed() {
        use chessdb::annotation::{Criterion, Predicate, Scope};
        use chessdb::text::TextMatch;
        let raw = header();
        let idx = Index::parse(&raw).unwrap();
        let h = idx.view(0).unwrap();
        let names = Names::default();
        let body=b"\0\0\x0c\xcf\x0b\x01\x0d\x0c\xbf\x0b\x03\x0c\x0e\x0froot\0before branch\0branch text\0";
        let ann =
            |scope, criterion| Expr::atom(RecordAtom::Annotation(Predicate::new(scope, criterion)));
        for (expr, yes) in [
            (
                ann(
                    Scope::Initial,
                    Criterion::Text {
                        value: "before branch".into(),
                        mode: TextMatch::Contains,
                    },
                ),
                true,
            ),
            (ann(Scope::VariationMove, Criterion::Symbol(3)), true),
            (ann(Scope::MainlineMove, Criterion::Symbol(3)), false),
            (
                ann(Scope::MainlineMove, Criterion::Symbol(1))
                    .and(ann(Scope::VariationMove, Criterion::Symbol(3))),
                true,
            ),
        ] {
            let plan = compile(&Query::new(expr)).unwrap();
            assert_eq!(
                Executor::new(&plan)
                    .matches(GameId(0), h, &names, || Ok(body), Cancellation::default())
                    .unwrap(),
                yes
            );
        }
        let plan = compile(&Query::new(ann(Scope::Any, Criterion::Symbol(5)).negate())).unwrap();
        assert!(
            Executor::new(&plan)
                .matches(
                    GameId(0),
                    h,
                    &names,
                    || Ok(&body[..body.len() - 1]),
                    Cancellation::default()
                )
                .is_err()
        );
    }
    #[test]
    fn witnesses_preserve_branch_paths_and_shared_projection() {
        let raw = header();
        let idx = Index::parse(&raw).unwrap();
        let h = idx.view(0).unwrap();
        let names = Names::default();
        let body = [0, 0, 0xcf, 13, 0xbf, 0xbf, 14, 13, 0xaf, 0xaf, 14, 0xcf, 15];
        let d4 =
            gigachess::fen::parse_fen("rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1")
                .unwrap();
        let expr = exact(&d4, VariationScope::AllVariations, 1, 100, 1)
            .expression()
            .clone();
        for projection in [Projection::FirstWitnessPerClause, Projection::AllWitnesses] {
            // Membership is trivially true but positive evidence must still be supplied.
            let q = Query::new(Expr::True.or(expr.clone())).with_projection(projection);
            let plan = compile(&q).unwrap();
            let mut e = Executor::new(&plan);
            let (matched, witnesses) = e
                .evaluate(GameId(7), h, &names, || Ok(&body), Cancellation::default())
                .unwrap();
            assert!(matched);
            assert_eq!(witnesses.len(), 1);
            let w = &witnesses[0];
            assert_eq!(w.game, GameId(7));
            assert_eq!(w.variation, [0, 0]);
            assert_eq!(w.ply, 1);
            assert_eq!(w.start_ply, 1);
            assert_eq!(
                w.next,
                Some(
                    gigachess::Move::quiet(
                        gigachess::Square::from_alg("d7").unwrap(),
                        gigachess::Square::from_alg("d5").unwrap()
                    )
                    .word()
                )
            );
        }
    }
    #[test]
    fn packed_calendar_native_shared_parity() {
        use chessdb::metadata::{DateRange, PartialDate};
        let names = Names::default();
        let ranges = [
            DateRange {
                from: Some(PartialDate {
                    year: 2000,
                    month: Some(2),
                    day: Some(1),
                }),
                to: Some(PartialDate {
                    year: 2000,
                    month: Some(2),
                    day: Some(29),
                }),
            },
            DateRange {
                from: Some(PartialDate {
                    year: 1900,
                    month: None,
                    day: None,
                }),
                to: Some(PartialDate {
                    year: 2001,
                    month: None,
                    day: None,
                }),
            },
            DateRange {
                from: None,
                to: Some(PartialDate {
                    year: 2000,
                    month: Some(2),
                    day: Some(28),
                }),
            },
        ];
        let mut raw = header();
        for range in ranges {
            for event in [false, true] {
                for negated in [false, true] {
                    let atom = Expr::atom(RecordAtom::Metadata(if event {
                        MetadataAtom::EventDate(range)
                    } else {
                        MetadataAtom::Date(range)
                    }));
                    let query = Query::new(if negated { atom.negate() } else { atom });
                    let plan = compile(&query).unwrap();
                    let native = DateSelection::compile(&query).unwrap().unwrap();
                    let mut generic = Executor::shared(&plan);
                    for year in [0u32, 1899, 1900, 1999, 2000, 2001, 2047] {
                        for month in 0..16u32 {
                            for day in 0..32u32 {
                                let date = (year << 9) | (month << 5) | day;
                                let packed = (if event {
                                    (4 << 9) | (month << 5) | day
                                } else {
                                    0
                                }) << 20;
                                raw[182 + 25..182 + 29]
                                    .copy_from_slice(&(date | packed).to_be_bytes());
                                let index = Index::parse(&raw).unwrap();
                                let h = index.view(0).unwrap();
                                let a = native.evaluate(h);
                                let b = generic.matches(
                                    GameId(0),
                                    h,
                                    &names,
                                    || panic!("date touched body"),
                                    Cancellation::default(),
                                );
                                assert_eq!(
                                    a, b,
                                    "year={year} month={month} day={day} event={event}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn packed_si5_calendar_matches_shared_reference() {
        use chessdb::metadata::{DateRange, PartialDate};
        let range = DateRange {
            from: Some(PartialDate {
                year: 2000,
                month: Some(2),
                day: Some(1),
            }),
            to: Some(PartialDate {
                year: 2000,
                month: Some(2),
                day: Some(29),
            }),
        };
        for event in [false, true] {
            for negated in [false, true] {
                let atom = Expr::atom(RecordAtom::Metadata(if event {
                    MetadataAtom::EventDate(range)
                } else {
                    MetadataAtom::Date(range)
                }));
                let q = Query::new(if negated { atom.negate() } else { atom });
                let plan = compile_reference(&q).unwrap();
                let mut generic = Executor::shared(&plan);
                let native = DateSelection::compile(&q).unwrap().unwrap();
                for year in [0u32, 1899, 1900, 1999, 2000, 2001, 2047] {
                    for month in 0..16u32 {
                        for day in 0..32u32 {
                            let raw = (year << 9) | (month << 5) | day;
                            for flags in [0, 8] {
                                let row = codec::si5::Row {
                                    dates: [raw, raw],
                                    flags,
                                    length: 3,
                                    ..Default::default()
                                };
                                let bytes = row.encode().unwrap();
                                let index = codec::si5::Index::parse(&bytes).unwrap();
                                let view = HeaderView5::new5(
                                    index.view(0).unwrap(),
                                    [None; 5],
                                    codec::TextEncoding::Utf8,
                                );
                                let a = native.evaluate(view.row());
                                let b = generic
                                    .evaluate5(
                                        GameId(0),
                                        &view,
                                        codec::TextEncoding::Utf8,
                                        || panic!("scalar date accessed body"),
                                        Cancellation::default(),
                                    )
                                    .map(|x| x.0);
                                assert_eq!(
                                    a, b,
                                    "year={year} month={month} day={day} event={event} negated={negated} flags={flags}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod rating_capability_tests {
    use super::*;
    use chessdb::metadata::{PlayerSide, RatingCategory, RatingKind, RatingSystem};
    #[test]
    fn rating_capabilities_follow_native_domain() {
        for side in [PlayerSide::White, PlayerSide::Black] {
            for system in [
                RatingSystem::Elo,
                RatingSystem::Generic,
                RatingSystem::Iccf,
                RatingSystem::Uscf,
                RatingSystem::Dwz,
                RatingSystem::Ecf,
            ] {
                for category in [
                    RatingCategory::Unspecified,
                    RatingCategory::Classical,
                    RatingCategory::Rapid,
                    RatingCategory::Blitz,
                    RatingCategory::Correspondence,
                ] {
                    let kind = RatingKind { system, category };
                    let expected = (0..=6)
                        .any(|code| crate::metadata_projection::rating_kind(code) == Some(kind));
                    assert_eq!(MainlineCaps.field(Field::Rating(side, kind)), expected);
                }
            }
        }
    }
}
