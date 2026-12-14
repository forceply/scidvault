//! Optional compiled query execution. Native engines may use individual algorithms.
use crate::matcher;
use chessdb::query::*;
use chessdb::text::{Needle, fold_into};
use chessdb::{GameId, MoveNumbering, OccurrenceRef};
use gigachess::move_event::{MoveAction, MoveEvent};
use gigachess::{Board, Color, ReachSignature, Role, Variant};
use std::collections::BTreeMap;
/// Optional annotation evaluator for reference replay, not part of metadata views.
pub trait EvaluationView: MetadataView {
    fn annotation(
        &self,
        _predicate: &crate::annotation::Compiled,
        _scratch: &mut String,
    ) -> Result<Truth> {
        Err(QueryError::Unsupported("annotation predicate"))
    }
}
#[inline]
fn add(v: &mut u64, n: u64) -> Result<()> {
    *v = v.checked_add(n).ok_or(QueryError::ResourceLimit)?;
    Ok(())
}
#[derive(Clone, Debug)]
enum BoardOp {
    Exact(Box<CompiledExact>),
    Material(Box<crate::material::Material>, usize),
    Fragment(matcher::Pattern),
    RoleCount(Color, Role, u8, u8),
    PawnMask(Color, u64),
}
// An exact atom's immutable forward proof. The logical target remains the
// authority for equality; the signature can only reject.
#[derive(Clone, Debug)]
struct CompiledExact {
    target: ExactPosition,
    reach: ReachSignature,
}
impl CompiledExact {
    fn new(target: &ExactPosition) -> Self {
        let pieces = |color| {
            [Role::Knight, Role::Bishop, Role::Rook, Role::Queen]
                .map(|role| target.piece_bb(color, role).count_ones() as u8)
        };
        let men = |color| {
            [
                Role::Pawn,
                Role::Knight,
                Role::Bishop,
                Role::Rook,
                Role::Queen,
                Role::King,
            ]
            .iter()
            .map(|&role| target.piece_bb(color, role).count_ones() as u8)
            .sum()
        };
        let wp = target.piece_bb(Color::White, Role::Pawn);
        let bp = target.piece_bb(Color::Black, Role::Pawn);
        Self {
            target: target.clone(),
            reach: ReachSignature {
                white_home_pawns: wp & 0x0000_0000_0000_ff00,
                black_home_pawns: bp & 0x00ff_0000_0000_0000,
                white_men: men(Color::White),
                black_men: men(Color::Black),
                white_pawns: wp.count_ones() as u8,
                black_pawns: bp.count_ones() as u8,
                white_pieces: pieces(Color::White),
                black_pieces: pieces(Color::Black),
            },
        }
    }
    #[inline]
    fn holds(&self, board: &Board) -> bool {
        self.target.holds(board)
    }
    #[inline]
    fn impossible(&self, board: &Board) -> bool {
        // Forward moves (including null and Chess960 castling) cannot
        // change the ruleset or recreate a lost castling right.
        if self.target.variant()
            != if board.is_chess960() {
                Variant::Chess960
            } else {
                Variant::Standard
            }
            || self.target.castling_rights() & !board.castling_rights() != 0
        {
            return true;
        }
        let wp = board.piece_bb(Color::White, Role::Pawn);
        let bp = board.piece_bb(Color::Black, Role::Pawn);
        // Be conservative for a custom/analysis board with a pawn on its
        // own back rank: that pawn could reach its nominal home rank.
        if wp & 0xff != 0 || bp & 0xff00_0000_0000_0000 != 0 {
            return false;
        }
        self.reach.unreachable_from(board)
    }
}
// Count/pawn/role reachability can change only after a pawn move or
// capture; a separate rights comparison covers quiet king/rook moves.
// Null and Chess960 castling require no special material recomputation.
#[inline]
fn reach_transition_changes(board: &Board, word: u16) -> bool {
    let mv = gigachess::Move::from_word(word);
    if mv.is_null() {
        return false;
    }
    let us = board.turn();
    board.piece_bb(us, Role::Pawn) & (1u64 << mv.from().index()) != 0
        || board.occ_color(us.other()) & (1u64 << mv.to().index()) != 0
}
// These facts are already available from the validated pre-move event.
#[inline]
fn event_changes(event: MoveEvent) -> (bool, bool) {
    match event.action {
        MoveAction::Null => (false, false),
        MoveAction::Piece {
            mover,
            resulting_role,
            captured,
            ..
        } => {
            let counts = captured.is_some() || mover.role != resulting_role;
            (counts, counts || mover.role == Role::Pawn)
        }
    }
}
/// Compiled, reusable exact-position probe for a native first-occurrence scan.
/// Equality is always canonical; an impossibility proof is sufficient, never
/// necessary. The caller owns continuation identity, cancellation and stream
/// validation. In particular, an uncertified decoder may not skip a suffix
/// whose corruption would otherwise be observable.
#[derive(Clone, Debug)]
pub struct ExactPositionProbe(CompiledExact);

/// Observation result for a single forward line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactProbeResult {
    Match,
    Continue,
    Impossible,
}

impl ExactPositionProbe {
    pub fn new(target: &ExactPosition) -> Self {
        Self(CompiledExact::new(target))
    }
    pub fn state(&self) -> ExactPositionProbeState<'_> {
        ExactPositionProbeState {
            target: &self.0,
            recheck: true,
            rights: 0,
        }
    }
}

/// Borrowed per-line state. Start a fresh state for each record or sibling.
/// No move-number or persistence counters are needed for first occurrence.
pub struct ExactPositionProbeState<'a> {
    target: &'a CompiledExact,
    recheck: bool,
    rights: u8,
}
impl ExactPositionProbeState<'_> {
    /// Observe the next board in a contiguous validated forward line.
    /// Board-only callers may omit advance_move; that merely forces a
    /// complete proof at the next observation.
    #[inline]
    pub fn observe_board(&mut self, board: &Board) -> ExactProbeResult {
        let rights = board.castling_rights();
        let check = self.recheck || self.rights != rights;
        self.rights = rights;
        self.recheck = true;
        if self.target.holds(board) {
            ExactProbeResult::Match
        } else if check && self.target.impossible(board) {
            ExactProbeResult::Impossible
        } else {
            ExactProbeResult::Continue
        }
    }
    /// Optional transition hint. The supplied word must be applied to this
    /// board before the next observation. A fresh branch must use a new state.
    #[inline]
    pub fn advance_move(&mut self, before: &Board, word: u16) {
        self.recheck = reach_transition_changes(before, word);
    }
    /// Apply a validated transition event before observing its post-move board.
    #[inline]
    pub fn advance_event(&mut self, event: MoveEvent) {
        self.recheck = event_changes(event).1;
    }
}

pub struct CompiledBoard(Expr<BoardOp>, bool, bool, usize, bool);
impl CompiledBoard {
    pub fn new(expr: &Expr<BoardAtom>) -> Result<Self> {
        expr.validate(BoardAtom::validate)?;
        let checkers = false;
        let mut material_bounds = false;
        let mut material_slots = 0;
        let mut exact_bounds = false;
        let compiled = expr.compile(&mut |a| {
            Ok(match a {
                BoardAtom::Exact(p) => {
                    exact_bounds = true;
                    BoardOp::Exact(Box::new(CompiledExact::new(p)))
                }
                BoardAtom::Fragment(f) => BoardOp::Fragment(matcher::Pattern::new(f)?),
                BoardAtom::Material(m) => {
                    material_bounds = true;
                    let slot = material_slots;
                    material_slots += 1;
                    BoardOp::Material(Box::new(crate::material::Material::new(m)?), slot)
                }
                BoardAtom::RoleCount {
                    color,
                    role,
                    min,
                    max,
                } => BoardOp::RoleCount(*color, *role, *min, *max),
                BoardAtom::PawnMask { color, mask } => BoardOp::PawnMask(*color, *mask),
                _ => return Err(QueryError::Unsupported("board atom")),
            })
        })?;
        Ok(Self(
            compiled,
            checkers,
            material_bounds,
            material_slots,
            exact_bounds,
        ))
    }
    pub fn needs_checkers(&self) -> bool {
        self.1
    }
    /// Conservative proof from a storage-provided overapproximation.
    /// For OR every alternative must be impossible; NOT is not inferred.
    pub fn material_impossible(&self, bounds: &crate::material::MaterialBounds) -> bool {
        if !self.2 {
            return false;
        }
        fn prove(e: &Expr<BoardOp>, b: &crate::material::MaterialBounds) -> bool {
            match e {
                Expr::False => true,
                Expr::Atom(BoardOp::Material(m, _)) => !m.may_match_bounds(b),
                Expr::All(v) => v.iter().any(|x| prove(x, b)),
                Expr::Any(v) => v.iter().all(|x| prove(x, b)),
                _ => false,
            }
        }
        prove(&self.0, bounds)
    }
    /// Sufficient, never necessary, proof that this board and every
    /// forward continuation cannot satisfy the expression. Negation never
    /// inherits a positive impossibility proof. The bound is valid only
    /// within the current line/subtree, not an unvisited sibling.
    pub fn future_impossible(&self, board: &Board) -> bool {
        self.future_impossible_impl(board, true)
    }
    fn future_impossible_impl(&self, board: &Board, exact: bool) -> bool {
        if !(self.2 || exact && self.4) {
            return false;
        }
        fn prove(expr: &Expr<BoardOp>, board: &Board, exact: bool) -> bool {
            match expr {
                Expr::False => true,
                Expr::Atom(BoardOp::Material(m, _)) => m.hopeless(board),
                Expr::Atom(BoardOp::Exact(p)) => exact && p.impossible(board),
                Expr::All(v) => v.iter().any(|x| prove(x, board, exact)),
                Expr::Any(v) => v.iter().all(|x| prove(x, board, exact)),
                _ => false,
            }
        }
        prove(&self.0, board, exact)
    }
    fn holds_cached(
        &self,
        board: &Board,
        cache: &mut [MaterialCache],
        epochs: MaterialEpochs,
    ) -> bool {
        self.0
            .evaluate(&mut |a| {
                Ok(Truth::known(match a {
                    BoardOp::Material(m, slot) => cache[*slot].holds(m, board, epochs),
                    BoardOp::Exact(p) => p.holds(board),
                    BoardOp::Fragment(p) => p.holds(board),
                    BoardOp::RoleCount(c, r, min, max) => {
                        matcher::material_holds(board, *c, *r, *min, *max)
                    }
                    BoardOp::PawnMask(c, m) => matcher::pawns_hold(board, *c, Some(*m)),
                }))
            })
            .expect("pure board evaluation")
            == Truth::Yes
    }
    fn future_impossible_cached(
        &self,
        board: &Board,
        cache: &mut [MaterialCache],
        epochs: MaterialEpochs,
        exact: bool,
    ) -> bool {
        if !(self.2 || exact && self.4) {
            return false;
        }
        fn prove(
            e: &Expr<BoardOp>,
            board: &Board,
            cache: &mut [MaterialCache],
            epochs: MaterialEpochs,
            exact: bool,
        ) -> bool {
            match e {
                Expr::False => true,
                Expr::Atom(BoardOp::Material(m, slot)) => cache[*slot].hopeless(m, board, epochs),
                Expr::Atom(BoardOp::Exact(p)) => exact && p.impossible(board),
                Expr::All(v) => v.iter().any(|x| prove(x, board, cache, epochs, exact)),
                Expr::Any(v) => v.iter().all(|x| prove(x, board, cache, epochs, exact)),
                _ => false,
            }
        }
        prove(&self.0, board, cache, epochs, exact)
    }
    pub fn holds(&self, board: &Board) -> bool {
        self.0
            .evaluate(&mut |a| {
                Ok(Truth::known(match a {
                    BoardOp::Exact(p) => p.holds(board),
                    BoardOp::Material(m, _) => m.holds(board),
                    BoardOp::Fragment(p) => p.holds(board),
                    BoardOp::RoleCount(c, r, min, max) => {
                        matcher::material_holds(board, *c, *r, *min, *max)
                    }
                    BoardOp::PawnMask(c, m) => matcher::pawns_hold(board, *c, Some(*m)),
                }))
            })
            .expect("pure board evaluation")
            == Truth::Yes
    }
}
/// P3 transition dependencies. Each material leaf has its own cache;
/// no position fragment or mixed expression is cached as a whole.
#[derive(Clone, Copy, Default)]
struct MaterialEpochs {
    counts: u64,
    pawns: u64,
}
impl MaterialEpochs {
    #[inline]
    fn advance_event(&mut self, event: MoveEvent) {
        let (counts, pawns) = event_changes(event);
        self.counts += u64::from(counts);
        self.pawns += u64::from(pawns);
    }

    fn advance(&mut self, b: &Board, word: u16) {
        let m = gigachess::Move::from_word(word);
        if m.is_null() {
            return;
        }
        let pawn = b.piece_bb(b.turn(), Role::Pawn) & (1u64 << (m.from().index() as u8)) != 0;
        if m.promotion().is_some()
            || b.occ_color(b.turn().other()) & (1u64 << (m.to().index() as u8)) != 0
            || (pawn && (m.from().index() as u8) % 8 != (m.to().index() as u8) % 8)
        {
            self.counts += 1;
            self.pawns += 1;
        } else if pawn {
            self.pawns += 1;
        }
    }
}
#[derive(Clone, Copy, Default)]
struct MaterialCache {
    epoch: u64,
    holds: Option<bool>,
    hopeless: Option<bool>,
}
impl MaterialCache {
    fn prepare(&mut self, m: &crate::material::Material, epochs: MaterialEpochs) {
        let e = if m.pawn_geometry_sensitive() {
            epochs.pawns
        } else {
            epochs.counts
        };
        if self.epoch != e {
            *self = Self {
                epoch: e,
                ..Default::default()
            };
        }
    }
    fn holds(&mut self, m: &crate::material::Material, b: &Board, e: MaterialEpochs) -> bool {
        self.prepare(m, e);
        *self.holds.get_or_insert_with(|| m.holds(b))
    }
    fn hopeless(&mut self, m: &crate::material::Material, b: &Board, e: MaterialEpochs) -> bool {
        // Hopelessness depends only on counts, but reusing the geometry
        // epoch is conservative and avoids a second cache key.
        self.prepare(m, e);
        *self.hopeless.get_or_insert_with(|| m.hopeless(b))
    }
}

/// Specialized mainline ID-only execution of one positive material
/// existential. All matching, numbering and persistence primitives are
/// shared with ReplayState. This is not a second query contract.
pub struct MaterialExistence<'a> {
    material: &'a crate::material::Material,
    window: Window,
}
impl<'a> Clone for MaterialExistence<'a> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for MaterialExistence<'_> {}
impl<'a> MaterialExistence<'a> {
    pub fn state(&self, start: &Board) -> MaterialExistenceState<'a> {
        MaterialExistenceState {
            material: self.material,
            window: self.window,
            labels: MoveLabels::new(start),
            cache: MaterialCache::default(),
            epochs: MaterialEpochs::default(),
            persistence: Persistence::default(),
            found: false,
            done: false,
        }
    }
}
pub struct MaterialExistenceState<'a> {
    material: &'a crate::material::Material,
    window: Window,
    labels: MoveLabels,
    cache: MaterialCache,
    epochs: MaterialEpochs,
    persistence: Persistence,
    found: bool,
    done: bool,
}
impl MaterialExistenceState<'_> {
    #[inline]
    pub fn found(&self) -> bool {
        self.found
    }
    #[inline]
    pub fn done(&self) -> bool {
        self.done
    }
    /// Observe a board position without requiring the outgoing move word.
    /// Pair with [`Self::advance_move`] when transitioning to the next ply
    /// so native decoders never copy a 96-byte `Board` per ply.
    #[inline]
    pub fn observe_board(&mut self, b: &Board, ply: u32) {
        if self.done {
            return;
        }
        let label = self.labels.at(ply, self.window.numbering());
        if label > u32::from(self.window.last()) {
            self.done = true;
            return;
        }
        let matched = label >= u32::from(self.window.first())
            && self.cache.holds(self.material, b, self.epochs);
        if self
            .persistence
            .observe(self.window, ply, label, matched)
            .is_some()
        {
            self.found = true;
            self.done = true;
            return;
        }
        if !matched && self.cache.hopeless(self.material, b, self.epochs) {
            self.done = true;
        }
    }
    /// Advance material transition epochs from the pre-move board and move word.
    #[inline]
    pub fn advance_move(&mut self, before: &Board, word: u16) {
        if !self.done {
            self.epochs.advance(before, word);
        }
    }
    /// Native contiguous replay, including the initial and terminal board.
    #[inline]
    pub fn observe(&mut self, b: &Board, ply: u32, next: Option<u16>) {
        self.observe_board(b, ply);
        if let Some(word) = next {
            self.advance_move(b, word);
        }
    }
}

/// Specialized stack-resident mainline ID-only execution of one positive
/// fragment existential. Shares matching, numbering and persistence with [`ReplayState`].
#[derive(Clone, Copy)]
pub struct FragmentExistence<'a> {
    pattern: &'a matcher::Pattern,
    window: Window,
}
impl<'a> FragmentExistence<'a> {
    pub fn state(&self, start: &Board) -> FragmentExistenceState<'a> {
        FragmentExistenceState {
            pattern: self.pattern,
            window: self.window,
            labels: MoveLabels::new(start),
            persistence: Persistence::default(),
            found: false,
            done: false,
        }
    }
}
pub struct FragmentExistenceState<'a> {
    pattern: &'a matcher::Pattern,
    window: Window,
    labels: MoveLabels,
    persistence: Persistence,
    found: bool,
    done: bool,
}
impl FragmentExistenceState<'_> {
    #[inline]
    pub fn found(&self) -> bool {
        self.found
    }
    #[inline]
    pub fn done(&self) -> bool {
        self.done
    }
    #[inline]
    pub fn observe_board(&mut self, b: &Board, ply: u32) {
        if self.done {
            return;
        }
        let label = self.labels.at(ply, self.window.numbering());
        if label > u32::from(self.window.last()) {
            self.done = true;
            return;
        }
        let matched = label >= u32::from(self.window.first()) && self.pattern.holds(b);
        if self
            .persistence
            .observe(self.window, ply, label, matched)
            .is_some()
        {
            self.found = true;
            self.done = true;
        }
    }
    #[inline]
    pub fn observe(&mut self, b: &Board, ply: u32, _next: Option<u16>) {
        self.observe_board(b, ply);
    }
}

/// Specialized stack-resident mainline ID-only execution of one positive
/// exact-position existential.
#[derive(Clone, Copy)]
pub struct ExactExistence<'a> {
    target: &'a CompiledExact,
    window: Window,
}
impl<'a> ExactExistence<'a> {
    pub fn state(&self, start: &Board) -> ExactExistenceState<'a> {
        ExactExistenceState {
            target: self.target,
            window: self.window,
            labels: MoveLabels::new(start),
            persistence: Persistence::default(),
            found: false,
            done: false,
            full_recheck: true,
            last_rights: start.castling_rights(),
        }
    }
}
pub struct ExactExistenceState<'a> {
    target: &'a CompiledExact,
    window: Window,
    labels: MoveLabels,
    persistence: Persistence,
    found: bool,
    done: bool,
    full_recheck: bool,
    last_rights: u8,
}
impl ExactExistenceState<'_> {
    #[inline]
    pub fn found(&self) -> bool {
        self.found
    }
    #[inline]
    pub fn done(&self) -> bool {
        self.done
    }
    /// Observe the next endpoint of a contiguous forward mainline.
    #[inline]
    pub fn observe_board(&mut self, b: &Board, ply: u32) {
        if self.done {
            return;
        }
        let label = self.labels.at(ply, self.window.numbering());
        if label > u32::from(self.window.last()) {
            self.done = true;
            return;
        }
        let matched = label >= u32::from(self.window.first()) && self.target.holds(b);
        let hit = if self.window.length() == 1 {
            matched
        } else {
            self.persistence
                .observe(self.window, ply, label, matched)
                .is_some()
        };
        if hit {
            self.found = true;
            self.done = true;
        } else if !matched
            && (self.full_recheck || self.last_rights != b.castling_rights())
            && self.target.impossible(b)
        {
            self.done = true;
        }
        self.last_rights = b.castling_rights();
        // A board-only caller that does not supply the transition gets a
        // full proof on the next observation; no stale cache is assumed.
        self.full_recheck = true;
    }
    /// Skip the whole invariant proof after a quiet non-pawn move unless
    /// castling rights change. A board-only caller still gets a full check.
    #[inline]
    pub fn advance_move(&mut self, before: &Board, word: u16) {
        if !self.done {
            self.full_recheck = reach_transition_changes(before, word);
        }
    }
    #[inline]
    pub fn observe(&mut self, b: &Board, ply: u32, next: Option<u16>) {
        self.observe_board(b, ply);
        if let Some(word) = next {
            self.advance_move(b, word);
        }
    }
}

/// Specialized stack-resident mainline ID-only execution of an independent
/// two-clause conjunction `Exists(Fragment) AND Exists(Material)`, terminating
/// as soon as either required clause becomes impossible/expired or both match.
#[derive(Clone, Copy)]
pub struct CombinedFragmentMaterial<'a> {
    pattern: &'a matcher::Pattern,
    fragment_window: Window,
    material: &'a crate::material::Material,
    material_window: Window,
}
impl<'a> CombinedFragmentMaterial<'a> {
    pub fn state(&self, start: &Board) -> CombinedFragmentMaterialState<'a> {
        CombinedFragmentMaterialState {
            pattern: self.pattern,
            fragment_window: self.fragment_window,
            fragment_persistence: Persistence::default(),
            fragment_found: false,
            material: self.material,
            material_window: self.material_window,
            material_persistence: Persistence::default(),
            material_found: false,
            labels: MoveLabels::new(start),
            cache: MaterialCache::default(),
            epochs: MaterialEpochs::default(),
            done: false,
        }
    }
}
pub struct CombinedFragmentMaterialState<'a> {
    pattern: &'a matcher::Pattern,
    fragment_window: Window,
    fragment_persistence: Persistence,
    fragment_found: bool,
    material: &'a crate::material::Material,
    material_window: Window,
    material_persistence: Persistence,
    material_found: bool,
    labels: MoveLabels,
    cache: MaterialCache,
    epochs: MaterialEpochs,
    done: bool,
}
impl CombinedFragmentMaterialState<'_> {
    #[inline]
    pub fn found(&self) -> bool {
        self.fragment_found && self.material_found
    }
    #[inline]
    pub fn done(&self) -> bool {
        self.done
    }
    #[inline]
    pub fn observe_board(&mut self, b: &Board, ply: u32) {
        if self.done {
            return;
        }
        if !self.fragment_found {
            let flabel = self.labels.at(ply, self.fragment_window.numbering());
            if flabel > u32::from(self.fragment_window.last()) {
                self.done = true;
                return;
            }
            let fmatched =
                flabel >= u32::from(self.fragment_window.first()) && self.pattern.holds(b);
            if self
                .fragment_persistence
                .observe(self.fragment_window, ply, flabel, fmatched)
                .is_some()
            {
                self.fragment_found = true;
                if self.material_found {
                    self.done = true;
                    return;
                }
            }
        }
        if !self.material_found {
            let mlabel = self.labels.at(ply, self.material_window.numbering());
            if mlabel > u32::from(self.material_window.last()) {
                self.done = true;
                return;
            }
            let mmatched = mlabel >= u32::from(self.material_window.first())
                && self.cache.holds(self.material, b, self.epochs);
            if self
                .material_persistence
                .observe(self.material_window, ply, mlabel, mmatched)
                .is_some()
            {
                self.material_found = true;
                if self.fragment_found {
                    self.done = true;
                }
            } else if !mmatched && self.cache.hopeless(self.material, b, self.epochs) {
                self.done = true;
            }
        }
    }
    #[inline]
    pub fn advance_move(&mut self, before: &Board, word: u16) {
        if !self.done && !self.material_found {
            self.epochs.advance(before, word);
        }
    }
    #[inline]
    pub fn observe(&mut self, b: &Board, ply: u32, next: Option<u16>) {
        self.observe_board(b, ply);
        if let Some(word) = next {
            self.advance_move(b, word);
        }
    }
}

/// Unified stack-resident mainline ID-only kernel for common 1- and 2-clause
/// board queries (including residual board plans once top-level metadata holds).
#[derive(Clone, Copy)]
pub enum MainlineKernel<'a> {
    Material(MaterialExistence<'a>),
    Fragment(FragmentExistence<'a>),
    Exact(ExactExistence<'a>),
    CombinedFragmentMaterial(CombinedFragmentMaterial<'a>),
}
impl<'a> MainlineKernel<'a> {
    pub fn state(self, start: &Board) -> MainlineKernelState<'a> {
        match self {
            Self::Material(k) => MainlineKernelState::Material(k.state(start)),
            Self::Fragment(k) => MainlineKernelState::Fragment(k.state(start)),
            Self::Exact(k) => MainlineKernelState::Exact(k.state(start)),
            Self::CombinedFragmentMaterial(k) => {
                MainlineKernelState::CombinedFragmentMaterial(k.state(start))
            }
        }
    }
}
pub enum MainlineKernelState<'a> {
    Material(MaterialExistenceState<'a>),
    Fragment(FragmentExistenceState<'a>),
    Exact(ExactExistenceState<'a>),
    CombinedFragmentMaterial(CombinedFragmentMaterialState<'a>),
}
impl MainlineKernelState<'_> {
    #[inline]
    pub fn found(&self) -> bool {
        match self {
            Self::Material(s) => s.found(),
            Self::Fragment(s) => s.found(),
            Self::Exact(s) => s.found(),
            Self::CombinedFragmentMaterial(s) => s.found(),
        }
    }
    #[inline]
    pub fn done(&self) -> bool {
        match self {
            Self::Material(s) => s.done(),
            Self::Fragment(s) => s.done(),
            Self::Exact(s) => s.done(),
            Self::CombinedFragmentMaterial(s) => s.done(),
        }
    }
    #[inline]
    pub fn observe_board(&mut self, b: &Board, ply: u32) {
        match self {
            Self::Material(s) => s.observe_board(b, ply),
            Self::Fragment(s) => s.observe_board(b, ply),
            Self::Exact(s) => s.observe_board(b, ply),
            Self::CombinedFragmentMaterial(s) => s.observe_board(b, ply),
        }
    }
    #[inline]
    pub fn advance_move(&mut self, before: &Board, word: u16) {
        match self {
            Self::Material(s) => s.advance_move(before, word),
            Self::CombinedFragmentMaterial(s) => s.advance_move(before, word),
            Self::Exact(s) => s.advance_move(before, word),
            Self::Fragment(_) => {}
        }
    }
    /// Apply exactly one validated event before observing the corresponding
    /// post-move board. Do not also call advance_move for that transition.
    /// The caller owns stream certification, start/branch identity and caches.
    #[inline]
    pub fn advance_event(&mut self, event: MoveEvent) {
        match self {
            Self::Material(s) if !s.done => s.epochs.advance_event(event),
            Self::CombinedFragmentMaterial(s) if !s.done && !s.material_found => {
                s.epochs.advance_event(event)
            }
            Self::Exact(s) if !s.done => s.full_recheck = event_changes(event).1,
            _ => {}
        }
    }
    #[inline]
    pub fn observe(&mut self, b: &Board, ply: u32, next: Option<u16>) {
        self.observe_board(b, ply);
        if let Some(word) = next {
            self.advance_move(b, word);
        }
    }
}

/// Observed execution facts, not storage-independent cost estimates.
/// Counts refer to eligible header records, not physical slots or I/O.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExecutionDiagnostics {
    pub header_only: bool,
    pub resumed_id_scan: bool,
    pub eligible_headers: u64,
    pub header_accepted: u64,
    pub header_rejected: u64,
    pub summary_records: u64,
    pub summary_decided: u64,
    pub summary_sampled: u64,
    pub summary_sample_possible: u64,
    pub replayed_records: u64,
    pub matches: u64,
    /// Distinct records whose annotation payloads were inspected.
    /// None means the operation did not measure this counter.
    pub annotation_payload_records: Option<u64>,
    /// Distinct records whose move topology was traversed for annotation
    /// attachment resolution. This is not necessarily a board replay.
    pub annotation_topology_records: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasuredPage {
    pub page: Page,
    pub diagnostics: ExecutionDiagnostics,
}

/// Exact membership count. Each qualifying record is observed once.
/// No ranking, metadata, heap, cursor or execution-mode branch.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchCount(u64);
impl MatchCount {
    #[inline(always)]
    pub fn observe(&mut self) -> Result<()> {
        add(&mut self.0, 1)
    }
    pub fn total(self) -> u64 {
        self.0
    }
}
/// Driver execution SPI: one bounded top-(limit+1) selection with an
/// optional native payload. Validate the cold cursor binding once, then
/// rank only canonical keys. The same implementation powers ID pages and
/// explorer rows; drivers with already ordered storage can use
/// PageRequest::finish_ordered instead.
///
/// Offer each qualifying record exactly once. Native keys must be produced
/// with this query's Sort::key semantics, including missing values and ID
/// tie-breaking. A precomputed key does not establish membership by itself.
pub struct RankedPage<'a, T> {
    prepared: PreparedPage<'a>,
    sort: Sort,
    limit: usize,
    after: Option<SortKey>,
    exact_total: bool,
    rows: BTreeMap<SortKey, T>,
    worst: Option<SortKey>,
    total: u64,
}
impl<'a, T> RankedPage<'a, T> {
    pub fn new(
        snapshot: Snapshot,
        query: &'a Query,
        request: &'a PageRequest,
        opening: Option<&'a ExactPosition>,
    ) -> Result<Self> {
        let prepared = request.prepare(snapshot, query, opening)?;
        let after = prepared.boundary();
        Ok(Self {
            prepared,
            sort: query.sort(),
            limit: request.limit(),
            after,
            exact_total: request.wants_total(),
            rows: BTreeMap::new(),
            worst: None,
            total: 0,
        })
    }
    #[inline]
    pub fn push(&mut self, id: GameId, view: &impl MetadataView, payload: T) -> Result<()> {
        if self.limit == 0 {
            return add(&mut self.total, 1);
        }
        self.push_ranked(self.sort.key(id, view)?, payload)
    }
    /// Driver already has a canonical key (e.g. from its native index).
    /// No header materialization or generic metadata lookup is required.
    #[inline]
    pub fn push_ranked(&mut self, key: SortKey, payload: T) -> Result<()> {
        add(&mut self.total, 1)?;
        if self.limit == 0
            || self.after.is_some_and(|after| key <= after)
            || self.worst.is_some_and(|worst| key > worst)
        {
            return Ok(());
        }
        self.rows.insert(key, payload);
        if self.rows.len() > self.limit + 1 {
            self.rows.pop_last();
        }
        if self.rows.len() == self.limit + 1 {
            self.worst = self.rows.last_key_value().map(|(k, _)| *k);
        }
        Ok(())
    }
    pub fn ordered_resume_after(&self) -> Option<GameId> {
        if self.sort == Sort::Id && !self.exact_total {
            self.after.map(|k| k.id())
        } else {
            None
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        self.sort == Sort::Id && !self.exact_total && self.rows.len() > self.limit
    }
    pub fn finish(mut self) -> Result<(Page, Vec<T>)> {
        let more = self.rows.len() > self.limit;
        if more {
            self.rows.pop_last();
        }
        let mut payloads = Vec::with_capacity(self.rows.len());
        let page = self.prepared.finish_ordered(
            self.rows.into_iter().map(|(k, v)| {
                payloads.push(v);
                k
            }),
            more,
            self.exact_total.then_some(self.total),
        )?;
        Ok((page, payloads))
    }
}

/// ID-only facade over the shared ranked selection. Count-only requests
/// have their own accumulator and never enter the ranking machinery.
pub struct PageCollector<'a>(PageExecution<'a>);
enum PageExecution<'a> {
    Count(MatchCount),
    Ranked(RankedPage<'a, ()>),
}
impl<'a> PageCollector<'a> {
    pub fn new(snapshot: Snapshot, query: &'a Query, request: &'a PageRequest) -> Result<Self> {
        if request.is_count_only() {
            request.validated_boundary(snapshot, query, None)?;
            Ok(Self(PageExecution::Count(MatchCount::default())))
        } else {
            Ok(Self(PageExecution::Ranked(RankedPage::new(
                snapshot, query, request, None,
            )?)))
        }
    }
    #[inline(always)]
    pub fn push(&mut self, id: GameId, view: &impl MetadataView) -> Result<()> {
        match &mut self.0 {
            PageExecution::Count(total) => total.observe(),
            PageExecution::Ranked(page) => page.push_ranked(page.sort.key(id, view)?, ()),
        }
    }
    pub fn ordered_resume_after(&self) -> Option<GameId> {
        match &self.0 {
            PageExecution::Count(_) => None,
            PageExecution::Ranked(page) => page.ordered_resume_after(),
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        match &self.0 {
            PageExecution::Count(_) => false,
            PageExecution::Ranked(page) => page.ordered_id_complete(),
        }
    }
    pub fn finish(self) -> Result<Page> {
        match self.0 {
            PageExecution::Count(total) => Ok(Page {
                ids: Vec::new(),
                next: None,
                exact_total: Some(total.total()),
            }),
            PageExecution::Ranked(page) => page.finish().map(|v| v.0),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerPage {
    pub rows: Vec<ExplorerRow>,
    pub snapshot: Snapshot,
    pub continuations: BTreeMap<Option<u16>, ExplorerStats>,
    pub total: u64,
    pub page: Page,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerOutput {
    Combined,
    Statistics,
    Rows,
}
impl ExplorerOutput {
    pub fn aggregates(self) -> bool {
        self != Self::Rows
    }
    pub fn ranks(self) -> bool {
        self != Self::Statistics
    }
}
impl ExplorerPage {
    pub fn into_statistics(self, query: &Query, target: &ExactPosition) -> OpeningStatistics {
        OpeningStatistics {
            snapshot: self.snapshot,
            selection: query.clone().with_sort(Sort::Id),
            target: target.clone(),
            continuations: self.continuations,
            total: self.total,
        }
    }
    pub fn into_rows(self) -> OpeningRows {
        OpeningRows {
            snapshot: self.snapshot,
            rows: self.rows,
            page: self.page,
        }
    }
}

#[derive(Clone, Debug)]
enum MetadataOp {
    Text(TextField, Needle),
    Number(NumberField, Option<u32>, Option<u32>),
    Date(chessdb::metadata::CompiledDateRange),
    EventDate(chessdb::metadata::CompiledDateRange),
    Rating(PlayerSide, RatingKind, Option<u32>, Option<u32>),
    ReportedCount(CountUnit, Option<u32>, Option<u32>),
    RatingPair(RatingRelation, Range),
    EcoRange(EcoRange),
    Score(Score),
    AwardMethod(AwardMethod),
    TimeControl(TimeControl),
    Presence(Field, bool),
}
pub struct CompiledMetadata(Expr<MetadataOp>);
fn fact<T>(f: Fact<T>, test: impl FnOnce(T) -> bool) -> Result<Truth> {
    match f {
        Fact::Value(v) => Ok(Truth::known(test(v))),
        Fact::Missing => Ok(Truth::Unknown),
        Fact::Undecodable => Err(QueryError::Undecodable("metadata field")),
        Fact::Unsupported => Err(QueryError::Unsupported("metadata field")),
    }
}
fn presence<T>(f: Fact<T>, want_present: bool) -> Result<Truth> {
    match f {
        Fact::Value(_) => Ok(Truth::known(want_present)),
        Fact::Missing => Ok(Truth::known(!want_present)),
        Fact::Undecodable => Err(QueryError::Undecodable("metadata presence")),
        Fact::Unsupported => Err(QueryError::Unsupported("metadata presence")),
    }
}
impl CompiledMetadata {
    /// This execution slice is deliberately metadata-only. Full expressions
    /// have one syntax; unimplemented temporal/terminal projection is refused
    /// rather than silently evaluated as an empty set.
    pub fn new(query: &Query, caps: &impl Capabilities) -> Result<Self> {
        validate_capabilities(query, caps)?;
        if query.projection() != Projection::Ids {
            return Err(QueryError::Unsupported("metadata projection"));
        }
        Ok(Self(query.expression().compile(&mut |a| {
            let RecordAtom::Metadata(m) = a else {
                return Err(QueryError::Unsupported("non-metadata execution"));
            };
            MetadataOp::compile(m, caps)
        })?))
    }
    pub fn evaluate(&self, view: &impl MetadataView, scratch: &mut String) -> Result<Truth> {
        self.0.evaluate(&mut |a| a.evaluate(view, scratch))
    }
}

impl MetadataOp {
    fn compile(m: &MetadataAtom, caps: &impl Capabilities) -> Result<Self> {
        if !m.fields().all(|f| caps.field(f)) {
            return Err(QueryError::Unsupported("metadata field"));
        }
        Ok(match m {
            MetadataAtom::Text { field, mode, value } => {
                Self::Text(*field, Needle::new(value, *mode).expect("validated needle"))
            }
            MetadataAtom::Number { field, min, max } => Self::Number(*field, *min, *max),
            MetadataAtom::Date(r) => Self::Date(chessdb::metadata::CompiledDateRange::new(*r)?),
            MetadataAtom::EventDate(r) => {
                Self::EventDate(chessdb::metadata::CompiledDateRange::new(*r)?)
            }
            MetadataAtom::Rating {
                side,
                kind,
                min,
                max,
            } => Self::Rating(*side, *kind, *min, *max),
            MetadataAtom::ReportedCount { unit, min, max } => {
                Self::ReportedCount(*unit, *min, *max)
            }
            MetadataAtom::RatingPair { relation, range } => Self::RatingPair(*relation, *range),
            MetadataAtom::EcoRange(r) => Self::EcoRange(*r),
            MetadataAtom::Score(s) => Self::Score(*s),
            MetadataAtom::AwardMethod(m) => Self::AwardMethod(*m),
            MetadataAtom::TimeControl(t) => Self::TimeControl(*t),
            MetadataAtom::Missing(f) => Self::Presence(*f, false),
            MetadataAtom::Present(f) => Self::Presence(*f, true),
            _ => return Err(QueryError::Unsupported("metadata atom")),
        })
    }
    fn evaluate(&self, view: &impl MetadataView, scratch: &mut String) -> Result<Truth> {
        match self {
            Self::Text(f, n) => fact(view.text(*f), |v| {
                scratch.clear();
                fold_into(v, scratch);
                n.matches_folded(scratch)
            }),
            Self::Number(f, min, max) => fact(view.number(*f), |v| {
                min.is_none_or(|n| v >= n) && max.is_none_or(|n| v <= n)
            }),
            Self::Date(r) => r.evaluate(view.date()),
            Self::EventDate(r) => r.evaluate(view.event_date()),
            Self::Rating(side, kind, min, max) => fact(view.rating(*side, *kind), |v| {
                min.is_none_or(|n| v >= n) && max.is_none_or(|n| v <= n)
            }),
            Self::ReportedCount(unit, min, max) => match view.reported_count(*unit) {
                Fact::Value(c) if c.unit == *unit => c.matches(*min, *max),
                Fact::Value(_) | Fact::Undecodable => {
                    Err(QueryError::Undecodable("reported count"))
                }
                Fact::Missing => Ok(Truth::Unknown),
                Fact::Unsupported => Err(QueryError::Unsupported("reported count")),
            },
            Self::RatingPair(relation, range) => rating_pair(view, *relation, *range),
            Self::EcoRange(r) => match view.eco_code() {
                Fact::Value(code) => eco_matches(code, *r),
                Fact::Missing => Ok(Truth::Unknown),
                Fact::Undecodable => Err(QueryError::Undecodable("ECO")),
                Fact::Unsupported => Err(QueryError::Unsupported("ECO")),
            },
            Self::Score(s) => fact(view.score(), |v| v == *s),
            Self::AwardMethod(m) => fact(view.award_method(), |v| v == *m),
            Self::TimeControl(t) => fact(view.time_controls(), |v| v.contains(*t)),
            Self::Presence(Field::EcoCode, p) => match view.eco_code() {
                Fact::Value(c) if !eco_valid(c) => Err(QueryError::Undecodable("ECO")),
                f => presence(f, *p),
            },
            Self::Presence(Field::Date, p) => presence(view.date(), *p),
            Self::Presence(Field::EventDate, p) => presence(view.event_date(), *p),
            Self::Presence(Field::Rating(side, kind), p) => presence(view.rating(*side, *kind), *p),
            Self::Presence(Field::ReportedCount(unit), p) => {
                presence(view.reported_count(*unit), *p)
            }
            Self::Presence(Field::Score, p) => presence(view.score(), *p),
            Self::Presence(Field::AwardMethod, p) => presence(view.award_method(), *p),
            Self::Presence(Field::TimeControl, p) => presence(view.time_controls(), *p),
            Self::Presence(Field::Text(f), p) => presence(view.text(*f), *p),
            Self::Presence(Field::Number(f), p) => presence(view.number(*f), *p),
            Self::Presence(_, _) => Err(QueryError::Unsupported("metadata field")),
        }
    }
}

#[derive(Clone, Debug)]
enum ReplayOp {
    Annotation(crate::annotation::Compiled),
    Metadata(MetadataOp),
    Exists(usize),
    Terminal(chessdb::metadata::Ending),
}
struct Clause {
    board: CompiledBoard,
    window: Window,
    positive: bool,
}

/// Seven-valued monotonic domain for flat, non-recursive, left-to-right
/// error-preserving Boolean replay termination:
/// - `YES` (0): constant `Ok(Truth::Yes)` for all remaining replay continuations.
/// - `NO` (1): constant `Ok(Truth::No)` for all remaining replay continuations.
/// - `YES_ERR` (2): constant `Ok(Truth::Yes)` or `Err(e)`, invariant to remaining replay.
/// - `NO_ERR` (3): constant `Ok(Truth::No)` or `Err(e)`, invariant to remaining replay.
/// - `EXT_CONST` (4): constant metadata/annotation outcome, invariant to remaining replay.
/// - `PEND_PURE` (5): pure board/terminal subexpression (`Ok(Yes)` or `Ok(No)`), still unsettled.
/// - `UNSETTLED` (6): outcome or error reachability may still depend on remaining replay.
mod bstate {
    pub const YES: u8 = 0;
    pub const NO: u8 = 1;
    pub const YES_ERR: u8 = 2;
    pub const NO_ERR: u8 = 3;
    pub const EXT_CONST: u8 = 4;
    pub const PEND_PURE: u8 = 5;
    pub const UNSETTLED: u8 = 6;

    pub const NOT: [u8; 7] = [
        NO,        // !YES
        YES,       // !NO
        NO_ERR,    // !YES_ERR
        YES_ERR,   // !NO_ERR
        EXT_CONST, // !EXT_CONST
        PEND_PURE, // !PEND_PURE
        UNSETTLED, // !UNSETTLED
    ];

    pub const AND: [[u8; 7]; 7] = [
        // lhs = YES: identity
        [YES, NO, YES_ERR, NO_ERR, EXT_CONST, PEND_PURE, UNSETTLED],
        // lhs = NO: short-circuits rhs
        [NO, NO, NO, NO, NO, NO, NO],
        // lhs = YES_ERR
        [
            YES_ERR, NO_ERR, YES_ERR, NO_ERR, EXT_CONST, UNSETTLED, UNSETTLED,
        ],
        // lhs = NO_ERR: short-circuits rhs if lhs did not error
        [NO_ERR, NO_ERR, NO_ERR, NO_ERR, NO_ERR, NO_ERR, NO_ERR],
        // lhs = EXT_CONST: if rhs is NO/NO_ERR, outcome is invariant NO_ERR
        [
            EXT_CONST, NO_ERR, EXT_CONST, NO_ERR, EXT_CONST, UNSETTLED, UNSETTLED,
        ],
        // lhs = PEND_PURE: if rhs is pure NO, both Yes/No branches yield Ok(No)
        [
            PEND_PURE, NO, UNSETTLED, UNSETTLED, UNSETTLED, PEND_PURE, UNSETTLED,
        ],
        // lhs = UNSETTLED
        [
            UNSETTLED, UNSETTLED, UNSETTLED, UNSETTLED, UNSETTLED, UNSETTLED, UNSETTLED,
        ],
    ];

    #[inline]
    pub const fn or(lhs: u8, rhs: u8) -> u8 {
        NOT[AND[NOT[lhs as usize] as usize][NOT[rhs as usize] as usize] as usize]
    }
}

#[derive(Clone, Copy, Debug)]
enum BoolInstr {
    PushConst(u8),
    PushExists(u8),
    PushTerminal(chessdb::metadata::Ending),
    Not,
    FoldAnd,
    FoldOr,
}

fn compile_bool_program(e: &Expr<ReplayOp>, out: &mut Vec<BoolInstr>) {
    match e {
        Expr::True => out.push(BoolInstr::PushConst(bstate::YES)),
        Expr::False => out.push(BoolInstr::PushConst(bstate::NO)),
        Expr::Atom(ReplayOp::Metadata(_) | ReplayOp::Annotation(_)) => {
            out.push(BoolInstr::PushConst(bstate::EXT_CONST));
        }
        Expr::Atom(ReplayOp::Exists(i)) => out.push(BoolInstr::PushExists(*i as u8)),
        Expr::Atom(ReplayOp::Terminal(ending)) => out.push(BoolInstr::PushTerminal(*ending)),
        Expr::Not(inner) => {
            compile_bool_program(inner, out);
            out.push(BoolInstr::Not);
        }
        Expr::All(children) => {
            compile_bool_program(&children[0], out);
            for child in &children[1..] {
                compile_bool_program(child, out);
                out.push(BoolInstr::FoldAnd);
            }
        }
        Expr::Any(children) => {
            compile_bool_program(&children[0], out);
            for child in &children[1..] {
                compile_bool_program(child, out);
                out.push(BoolInstr::FoldOr);
            }
        }
        _ => out.push(BoolInstr::PushConst(bstate::UNSETTLED)),
    }
}

fn is_pure_metadata_expr(e: &Expr<ReplayOp>) -> bool {
    match e {
        Expr::True | Expr::False | Expr::Atom(ReplayOp::Metadata(_)) => true,
        Expr::Not(x) => is_pure_metadata_expr(x),
        Expr::All(v) | Expr::Any(v) => v.iter().all(is_pure_metadata_expr),
        _ => false,
    }
}

fn is_pure_board_expr(e: &Expr<ReplayOp>) -> bool {
    match e {
        Expr::True | Expr::False | Expr::Atom(ReplayOp::Exists(_) | ReplayOp::Terminal(_)) => true,
        Expr::Not(x) => is_pure_board_expr(x),
        Expr::All(v) | Expr::Any(v) => v.iter().all(is_pure_board_expr),
        _ => false,
    }
}

/// One compiled record expression and all its existential board clauses.
/// Native backends drive one board traversal. The same-board conjunction
/// is compiled as one board expression, not several existential lanes.
/// Terminal classification uses the final mainline board only. Future
/// sequence and cross-database criteria remain outside this slice.
pub struct ReplayPlan {
    expression: Expr<ReplayOp>,
    clauses: Vec<Clause>,
    projection: Projection,
    terminal: bool,
    needs_checkers: bool,
    needs_variation_checkers: bool,
    needs_variations: bool,
    has_material_bounds: bool,
    has_exact_bounds: bool,
    has_non_board_ops: bool,
    annotation_demand: Option<chessdb::annotation::Demand>,
    bool_program: Vec<BoolInstr>,
    metadata_prefix_count: Option<usize>,
    clause_mask: u64,
    positive_mask: u64,
    all_variation_mask: u64,
    more_witness_mask: u64,
}
impl ReplayPlan {
    pub fn new(query: &Query, caps: &impl Capabilities) -> Result<Self> {
        validate_capabilities(query, caps)?;
        fn compile(
            e: &Expr<RecordAtom>,
            caps: &impl Capabilities,
            positive: bool,
            clauses: &mut Vec<Clause>,
            terminal: &mut bool,
            has_non_board_ops: &mut bool,
            annotation_demand: &mut Option<chessdb::annotation::Demand>,
        ) -> Result<Expr<ReplayOp>> {
            Ok(match e {
                Expr::True => Expr::True,
                Expr::False => Expr::False,
                Expr::Atom(RecordAtom::Annotation(a)) => {
                    *has_non_board_ops = true;
                    // The whole query was validated above. An explicit inventory
                    // uses the predicate-and-inventory capability, not the
                    // default-inventory annotation capability.
                    let compiled = crate::annotation::Compiled::new(a)?;
                    let d = compiled.demand();
                    *annotation_demand = Some(match *annotation_demand {
                        Some(prev) => prev.union(d),
                        None => d,
                    });
                    Expr::Atom(ReplayOp::Annotation(compiled))
                }
                Expr::Atom(RecordAtom::Metadata(m)) => {
                    *has_non_board_ops = true;
                    Expr::Atom(ReplayOp::Metadata(MetadataOp::compile(m, caps)?))
                }
                Expr::Atom(RecordAtom::Extension(_)) => {
                    return Err(QueryError::Unsupported(
                        "native extension compiler required",
                    ));
                }
                Expr::Atom(RecordAtom::Terminal(e)) => {
                    *terminal = true;
                    Expr::Atom(ReplayOp::Terminal(*e))
                }
                Expr::Atom(RecordAtom::Exists(p)) => {
                    if clauses.len() >= 64 {
                        return Err(QueryError::ResourceLimit);
                    }
                    let i = clauses.len();
                    clauses.push(Clause {
                        board: CompiledBoard::new(&p.expression)?,
                        window: p.window,
                        positive,
                    });
                    Expr::Atom(ReplayOp::Exists(i))
                }
                Expr::Not(x) => Expr::Not(Box::new(compile(
                    x,
                    caps,
                    !positive,
                    clauses,
                    terminal,
                    has_non_board_ops,
                    annotation_demand,
                )?)),
                Expr::All(v) => Expr::All(
                    v.iter()
                        .map(|x| {
                            compile(
                                x,
                                caps,
                                positive,
                                clauses,
                                terminal,
                                has_non_board_ops,
                                annotation_demand,
                            )
                        })
                        .collect::<Result<_>>()?,
                ),
                Expr::Any(v) => Expr::Any(
                    v.iter()
                        .map(|x| {
                            compile(
                                x,
                                caps,
                                positive,
                                clauses,
                                terminal,
                                has_non_board_ops,
                                annotation_demand,
                            )
                        })
                        .collect::<Result<_>>()?,
                ),
                _ => return Err(QueryError::Unsupported("record expression")),
            })
        }
        let mut clauses = Vec::new();
        let mut terminal = false;
        let mut has_non_board_ops = false;
        let mut annotation_demand = None;
        let expression = compile(
            query.expression(),
            caps,
            true,
            &mut clauses,
            &mut terminal,
            &mut has_non_board_ops,
            &mut annotation_demand,
        )?;
        let needs_checkers = terminal || clauses.iter().any(|c| c.board.needs_checkers());
        let needs_variation_checkers = clauses
            .iter()
            .any(|c| c.window.scope() == VariationScope::AllVariations && c.board.needs_checkers());
        let needs_variations = clauses
            .iter()
            .any(|c| c.window.scope() == VariationScope::AllVariations);
        let has_material_bounds = clauses.iter().any(|c| c.board.2);
        let has_exact_bounds = clauses.iter().any(|c| c.board.4);
        // Compilation caps the lane count at 64; every mask bit is a
        // clause index, not a reordered evaluation slot.
        let clause_mask = u64::MAX
            .checked_shr((64 - clauses.len()) as u32)
            .unwrap_or(0);
        let mut positive_mask = 0;
        let mut all_variation_mask = 0;
        for (i, c) in clauses.iter().enumerate() {
            if c.positive {
                positive_mask |= 1u64 << i;
            }
            if c.window.scope() == VariationScope::AllVariations {
                all_variation_mask |= 1u64 << i;
            }
        }
        let more_witness_mask = match query.projection() {
            Projection::AllWitnesses => positive_mask,
            Projection::FirstWitnessPerClause => positive_mask & all_variation_mask,
            _ => 0,
        };
        let mut bool_program = Vec::new();
        compile_bool_program(&expression, &mut bool_program);
        let metadata_prefix_count = if let Expr::All(v) = &expression {
            let k = v.iter().take_while(|x| is_pure_metadata_expr(x)).count();
            if k > 0 && k < v.len() && v[k..].iter().all(is_pure_board_expr) {
                Some(k)
            } else {
                None
            }
        } else {
            None
        };
        Ok(Self {
            expression,
            clauses,
            projection: query.projection(),
            terminal,
            needs_checkers,
            needs_variation_checkers,
            needs_variations,
            has_material_bounds,
            has_exact_bounds,
            has_non_board_ops,
            annotation_demand,
            bool_program,
            metadata_prefix_count,
            clause_mask,
            positive_mask,
            all_variation_mask,
            more_witness_mask,
        })
    }
    fn single_clause_kernel(&self, idx: usize) -> Option<MainlineKernel<'_>> {
        let c = self.clauses.get(idx)?;
        if c.window.scope() != VariationScope::Mainline {
            return None;
        }
        match &c.board.0 {
            Expr::Atom(BoardOp::Material(m, _)) => {
                Some(MainlineKernel::Material(MaterialExistence {
                    material: m,
                    window: c.window,
                }))
            }
            Expr::Atom(BoardOp::Fragment(p)) => Some(MainlineKernel::Fragment(FragmentExistence {
                pattern: p,
                window: c.window,
            })),
            Expr::Atom(BoardOp::Exact(target)) => Some(MainlineKernel::Exact(ExactExistence {
                target,
                window: c.window,
            })),
            _ => None,
        }
    }
    fn pair_clause_kernel(&self, a: usize, b: usize) -> Option<MainlineKernel<'_>> {
        let ca = self.clauses.get(a)?;
        let cb = self.clauses.get(b)?;
        if ca.window.scope() != VariationScope::Mainline
            || cb.window.scope() != VariationScope::Mainline
        {
            return None;
        }
        match (&ca.board.0, &cb.board.0) {
            (
                Expr::Atom(BoardOp::Fragment(pattern)),
                Expr::Atom(BoardOp::Material(material, _)),
            ) => Some(MainlineKernel::CombinedFragmentMaterial(
                CombinedFragmentMaterial {
                    pattern,
                    fragment_window: ca.window,
                    material,
                    material_window: cb.window,
                },
            )),
            (
                Expr::Atom(BoardOp::Material(material, _)),
                Expr::Atom(BoardOp::Fragment(pattern)),
            ) => Some(MainlineKernel::CombinedFragmentMaterial(
                CombinedFragmentMaterial {
                    pattern,
                    fragment_window: cb.window,
                    material,
                    material_window: ca.window,
                },
            )),
            _ => None,
        }
    }
    /// Specialized stack-resident kernel for pure-board mainline `Projection::Ids` plans.
    pub fn mainline_kernel(&self) -> Option<MainlineKernel<'_>> {
        if self.projection != Projection::Ids || self.terminal || self.has_non_board_ops {
            return None;
        }
        match &self.expression {
            Expr::Atom(ReplayOp::Exists(i)) => self.single_clause_kernel(*i),
            Expr::All(v) => match v.as_slice() {
                [Expr::Atom(ReplayOp::Exists(i))] => self.single_clause_kernel(*i),
                [
                    Expr::Atom(ReplayOp::Exists(a)),
                    Expr::Atom(ReplayOp::Exists(b)),
                ] => self.pair_clause_kernel(*a, *b),
                _ => None,
            },
            _ => None,
        }
    }
    /// Specialized stack-resident board kernel usable either directly (when
    /// `!has_non_board_ops`) or after [`Self::evaluate_metadata_prefix`] returns
    /// `Ok(Truth::Yes)` for a top-level `Metadata AND Board` conjunction.
    pub fn residual_mainline_kernel(&self) -> Option<MainlineKernel<'_>> {
        if let Some(k) = self.mainline_kernel() {
            return Some(k);
        }
        if self.projection != Projection::Ids || self.terminal {
            return None;
        }
        let k = self.metadata_prefix_count?;
        let Expr::All(v) = &self.expression else {
            return None;
        };
        match &v[k..] {
            [Expr::Atom(ReplayOp::Exists(i))] => self.single_clause_kernel(*i),
            [
                Expr::Atom(ReplayOp::Exists(a)),
                Expr::Atom(ReplayOp::Exists(b)),
            ] => self.pair_clause_kernel(*a, *b),
            _ => None,
        }
    }
    /// Evaluate the leading metadata subtrees of a top-level `Metadata AND Board`
    /// conjunction in exact left-to-right order, returning `Ok(Truth::Yes)` when
    /// there is no metadata prefix (and `!has_non_board_ops`) or when every
    /// leading metadata subtree holds.
    pub fn evaluate_metadata_prefix(
        &self,
        view: &impl MetadataView,
        scratch: &mut String,
    ) -> Result<Truth> {
        if !self.has_non_board_ops {
            return Ok(Truth::Yes);
        }
        let Some(k) = self.metadata_prefix_count else {
            return Ok(Truth::Unknown);
        };
        let Expr::All(v) = &self.expression else {
            return Ok(Truth::Unknown);
        };
        let mut unknown = false;
        for child in &v[..k] {
            let t = child.evaluate(&mut |op| match op {
                ReplayOp::Metadata(m) => m.evaluate(view, scratch),
                _ => Ok(Truth::Unknown),
            })?;
            match t {
                Truth::No => return Ok(Truth::No),
                Truth::Unknown => unknown = true,
                Truth::Yes => {}
            }
        }
        Ok(if unknown { Truth::Unknown } else { Truth::Yes })
    }
    pub fn material_existence(&self) -> Option<MaterialExistence<'_>> {
        match self.mainline_kernel()? {
            MainlineKernel::Material(m) => Some(m),
            _ => None,
        }
    }
    pub fn fragment_existence(&self) -> Option<FragmentExistence<'_>> {
        match self.mainline_kernel()? {
            MainlineKernel::Fragment(f) => Some(f),
            _ => None,
        }
    }
    pub fn exact_existence(&self) -> Option<ExactExistence<'_>> {
        match self.mainline_kernel()? {
            MainlineKernel::Exact(e) => Some(e),
            _ => None,
        }
    }
    pub fn combined_fragment_material(&self) -> Option<CombinedFragmentMaterial<'_>> {
        match self.mainline_kernel()? {
            MainlineKernel::CombinedFragmentMaterial(c) => Some(c),
            _ => None,
        }
    }
    #[inline]
    pub fn has_non_board_ops(&self) -> bool {
        self.has_non_board_ops
    }
    #[inline]
    pub fn is_terminal(&self) -> bool {
        self.terminal
    }
    #[inline]
    pub fn annotation_demand(&self) -> Option<chessdb::annotation::Demand> {
        self.annotation_demand
    }
    #[inline]
    pub fn needs_replay(&self) -> bool {
        self.terminal || !self.clauses.is_empty()
    }
    #[inline]
    pub fn needs_checkers(&self) -> bool {
        self.needs_checkers
    }
    #[inline]
    pub fn needs_variation_checkers(&self) -> bool {
        self.needs_variation_checkers
    }
    #[inline]
    pub fn needs_variations(&self) -> bool {
        self.needs_variations
    }
    /// A conservative header-only decision: unobserved replay predicates
    /// are Unknown. Any needed decoding error defers to complete execution,
    /// preserving Boolean short-circuit error semantics.
    pub fn header_decision(&self, view: &impl MetadataView, scratch: &mut String) -> Option<bool> {
        match self.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Annotation(_) | ReplayOp::Exists(_) | ReplayOp::Terminal(_) => {
                Ok(Truth::Unknown)
            }
        }) {
            Ok(Truth::Yes) => Some(true),
            Ok(Truth::No) => Some(false),
            _ => None,
        }
    }
    /// Native backends may share one borrowed annotation traversal across
    /// these compiled leaves. The expression and its truth rules remain
    /// owned by this plan; references are valid only for the plan lifetime.
    pub fn annotation_predicates(&self) -> Vec<&crate::annotation::Compiled> {
        fn visit<'a>(e: &'a Expr<ReplayOp>, out: &mut Vec<&'a crate::annotation::Compiled>) {
            match e {
                Expr::Atom(ReplayOp::Annotation(a)) => out.push(a),
                Expr::All(v) | Expr::Any(v) => {
                    for e in v {
                        visit(e, out);
                    }
                }
                Expr::Not(e) => visit(e, out),
                _ => {}
            }
        }
        let mut out = Vec::new();
        visit(&self.expression, &mut out);
        out
    }
    /// Conservative pre-replay decision using actual stored annotation facts
    /// and optional proven-false board lanes. An unresolved board/terminal
    /// predicate stays Unknown. A decoding error defers to final evaluation
    /// (where the ordinary Boolean short circuit determines whether needed).
    /// Only membership may be accepted early; requested positive board
    /// witnesses still require traversal.
    pub fn annotation_decision(
        &self,
        view: &impl EvaluationView,
        scratch: &mut String,
        excluded: u64,
    ) -> Option<bool> {
        match self.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Annotation(a) => view.annotation(a, scratch),
            ReplayOp::Exists(i) if excluded & (1u64 << i) != 0 => Ok(Truth::No),
            ReplayOp::Exists(_) | ReplayOp::Terminal(_) => Ok(Truth::Unknown),
        }) {
            Ok(Truth::Yes) => Some(true),
            Ok(Truth::No) => Some(false),
            _ => None,
        }
    }
    #[inline]
    pub fn has_material_bounds(&self) -> bool {
        self.has_material_bounds
    }
    #[inline]
    fn eval_bool_program(
        &self,
        ending: Option<chessdb::metadata::Ending>,
        mut clause_state: impl FnMut(usize) -> u8,
    ) -> u8 {
        // Expr::validate caps expression depth at 32; binary folding uses <= depth + 2 slots.
        let mut stack = [bstate::UNSETTLED; 40];
        let mut sp = 0usize;
        for &instr in &self.bool_program {
            match instr {
                BoolInstr::PushConst(s) => {
                    stack[sp] = s;
                    sp += 1;
                }
                BoolInstr::PushExists(i) => {
                    stack[sp] = clause_state(usize::from(i));
                    sp += 1;
                }
                BoolInstr::PushTerminal(expected) => {
                    stack[sp] = match ending {
                        Some(actual) if actual == expected => bstate::YES,
                        Some(_) => bstate::NO,
                        None => bstate::PEND_PURE,
                    };
                    sp += 1;
                }
                BoolInstr::Not => {
                    stack[sp - 1] = bstate::NOT[stack[sp - 1] as usize];
                }
                BoolInstr::FoldAnd => {
                    let rhs = stack[sp - 1] as usize;
                    let lhs = stack[sp - 2] as usize;
                    stack[sp - 2] = bstate::AND[lhs][rhs];
                    sp -= 1;
                }
                BoolInstr::FoldOr => {
                    let rhs = stack[sp - 1];
                    let lhs = stack[sp - 2];
                    stack[sp - 2] = bstate::or(lhs, rhs);
                    sp -= 1;
                }
            }
        }
        stack[0]
    }
    /// Each bit proves that the corresponding existential cannot match
    /// anywhere in its eligible scope. A covered early prefix may tighten
    /// the full-game bounds only when the whole requested window fits.
    pub fn material_exclusions(
        &self,
        full: &crate::material::MaterialBounds,
        early: Option<(u16, &crate::material::MaterialBounds, u32)>,
    ) -> u64 {
        self.clauses.iter().enumerate().fold(0, |mask, (i, c)| {
            let excluded = c.board.material_impossible(full)
                || early.is_some_and(|(fen, b, labels)| {
                    let start = if c.window.numbering() == MoveNumbering::Relative {
                        1
                    } else {
                        u32::from(fen)
                    };
                    u32::from(c.window.last()) < start
                        || (u32::from(c.window.last()) < start + labels
                            && c.board.material_impossible(b))
                });
            if excluded { mask | (1u64 << i) } else { mask }
        })
    }
    /// Evaluate only definitive record-level results from an exclusion
    /// proof. A proved false existential under record NOT can prove true;
    /// a possible existential remains Unknown. No witnesses are invented.
    pub fn summary_decision(
        &self,
        view: &impl MetadataView,
        scratch: &mut String,
        excluded: u64,
    ) -> Option<bool> {
        match self.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Exists(i) if excluded & (1u64 << i) != 0 => Ok(Truth::No),
            ReplayOp::Annotation(_) | ReplayOp::Exists(_) | ReplayOp::Terminal(_) => {
                Ok(Truth::Unknown)
            }
        }) {
            Ok(Truth::Yes) => Some(true),
            Ok(Truth::No) => Some(false),
            _ => None,
        }
    }
    pub fn state(&self) -> ReplayState<'_> {
        ReplayState {
            plan: self,
            found: 0,
            impossible: 0,
            variations: self.needs_variations(),
            material_cache: self
                .clauses
                .iter()
                .map(|c| vec![MaterialCache::default(); c.board.3])
                .collect(),
            material_epochs: MaterialEpochs::default(),
            exact_recheck: true,
            exact_rights: 0,
            runs: vec![Persistence::default(); self.clauses.len()],
            witnesses: Vec::new(),
            witness_bytes: 0,
            ending: None,
        }
    }
}
/// The caller saves/restores only branch-local runs. Record-level existence
/// survives branch changes, so separate predicates may match on siblings.
pub struct ReplayState<'a> {
    plan: &'a ReplayPlan,
    found: u64,
    impossible: u64,
    variations: bool,
    material_cache: Vec<Vec<MaterialCache>>,
    material_epochs: MaterialEpochs,
    exact_recheck: bool,
    exact_rights: u8,
    runs: Vec<Persistence>,
    witnesses: Vec<Witness>,
    witness_bytes: usize,
    ending: Option<chessdb::metadata::Ending>,
}
impl ReplayState<'_> {
    /// Seed only globally proven false existential lanes after reset.
    /// These bounds apply to all eligible branches, not a sibling checkpoint.
    pub fn exclude_material(&mut self, excluded: u64) {
        self.impossible |= excluded & self.plan.clause_mask;
    }
    pub fn reset(&mut self) {
        self.found = 0;
        self.impossible = 0;
        self.clear_material_cache();
        self.runs.fill(Persistence::default());
        self.witnesses.clear();
        self.witness_bytes = 0;
        self.ending = None;
    }
    /// True when no additional board can change any existential truth
    /// or requested evidence. Use only on a validated native stream.
    pub fn needs_variations(&self) -> bool {
        self.variations
    }
    pub fn needs_checkers(&self) -> bool {
        self.plan.needs_checkers()
    }
    pub fn needs_variation_checkers(&self) -> bool {
        self.plan.needs_variation_checkers()
    }
    #[inline]
    fn active_mask(&self) -> u64 {
        self.plan.clause_mask & !self.impossible & (!self.found | self.plan.more_witness_mask)
    }
    #[inline]
    fn root_can_stop(&self, root: u8, active: u64) -> bool {
        match root {
            bstate::NO | bstate::NO_ERR => true,
            bstate::YES | bstate::YES_ERR | bstate::EXT_CONST => {
                self.plan.projection == Projection::Ids || active & self.plan.positive_mask == 0
            }
            _ => false,
        }
    }
    #[inline]
    fn eval_root(&self, false_mask: u64) -> u8 {
        self.plan.eval_bool_program(self.ending, |i| {
            let bit = 1u64 << i;
            if self.found & bit != 0 {
                bstate::YES
            } else if false_mask & bit != 0 {
                bstate::NO
            } else {
                bstate::PEND_PURE
            }
        })
    }
    pub fn decided(&self) -> bool {
        if self.plan.terminal && self.ending.is_none() {
            return false;
        }
        let active = self.active_mask();
        active == 0 || self.root_can_stop(self.eval_root(self.impossible), active)
    }
    // Remove only still-active lanes. Found/impossible lanes have their
    // own record truth and never need an additional window calculation.
    #[inline]
    fn unexpired(&self, active: u64, labels: MoveLabels, ply: u32) -> u64 {
        let mut pending = active;
        let mut remaining = active;
        while pending != 0 {
            let i = pending.trailing_zeros() as usize;
            let bit = 1u64 << i;
            pending &= pending - 1;
            let w = self.plan.clauses[i].window;
            if labels.at(ply, w.numbering()) > u32::from(w.last()) {
                remaining &= !bit;
            }
        }
        remaining
    }
    /// No later endpoint on this line or a descendant anchored here can
    /// supply new requested evidence. A native backend may skip the suffix
    /// only when it has already visited all earlier branch anchors.
    pub fn line_exhausted(&self, labels: MoveLabels, ply: u32, variation: bool) -> bool {
        let active = self.active_mask();
        if variation {
            return self.decided()
                || self.unexpired(active & self.plan.all_variation_mask, labels, ply) == 0;
        }
        if self.plan.terminal && self.ending.is_none() {
            return false;
        }
        let remaining = self.unexpired(active, labels, ply);
        remaining == 0
            || self.root_can_stop(
                self.eval_root(self.impossible | (active & !remaining)),
                remaining,
            )
    }
    // Preserve the exact historical decided() || line_exhausted() result,
    // including conservative abstract error states. When no active window
    // expires, a second Boolean-program evaluation cannot change anything.
    fn stop_after_observe(&self, labels: MoveLabels, ply: u32, variation: bool) -> bool {
        if variation {
            return self.line_exhausted(labels, ply, true);
        }
        if self.plan.terminal && self.ending.is_none() {
            return false;
        }
        let active = self.active_mask();
        if active == 0 || self.root_can_stop(self.eval_root(self.impossible), active) {
            return true;
        }
        let remaining = self.unexpired(active, labels, ply);
        if remaining == active {
            return false;
        }
        remaining == 0
            || self.root_can_stop(
                self.eval_root(self.impossible | (active & !remaining)),
                remaining,
            )
    }
    /// A backend may reuse its own branch stack and these buffers.
    pub fn save_prefix(&self, out: &mut Vec<Persistence>) {
        out.clear();
        out.extend_from_slice(&self.runs);
    }
    pub fn restore_prefix(&mut self, prefix: &[Persistence]) -> Result<()> {
        if prefix.len() != self.runs.len() {
            return Err(QueryError::Invalid("branch checkpoint width"));
        }
        self.runs.copy_from_slice(prefix);
        Ok(())
    }
    fn clear_material_cache(&mut self) {
        self.material_epochs = MaterialEpochs::default();
        self.exact_recheck = true;
        self.exact_rights = 0;
        for cache in &mut self.material_cache {
            cache.fill(MaterialCache::default());
        }
    }
    /// Stateless-board callers retain uncached semantics.
    pub fn observe(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
    ) -> Result<()> {
        self.clear_material_cache();
        self.observe_impl(board, labels, endpoint, false, false)
    }
    /// Native validated contiguous replay only: each next word must be
    /// applied to this board before the next call. Cache reuse is initially
    /// mainline-only; any all-variation plan uses the uncached evaluator.
    pub fn observe_native(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
    ) -> Result<()> {
        let reuse = !self.variations && self.plan.has_material_bounds();
        self.observe_impl(board, labels, endpoint, reuse, true)?;
        if (reuse || (!self.variations && self.plan.has_exact_bounds))
            && let Some(word) = endpoint.next
        {
            self.advance_move(board, word);
        }
        Ok(())
    }
    /// Observe and test the same stopping condition as `decided() ||
    /// line_exhausted(labels, endpoint.ply, !endpoint.variation.is_empty())`.
    /// Like those methods, the caller must respect validated-stream and
    /// branch-anchor requirements before skipping a suffix.
    #[inline]
    pub fn observe_native_and_stop(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
    ) -> Result<bool> {
        let ply = endpoint.ply;
        let variation = !endpoint.variation.is_empty();
        self.observe_native(board, labels, endpoint)?;
        Ok(self.stop_after_observe(labels, ply, variation))
    }
    /// Zero-copy mainline `Projection::Ids` observation without buffering a
    /// 96-byte `Board` to pair with the next move word. Call [`Self::advance_move`]
    /// when applying the outgoing move. Requires `!self.plan.is_terminal()` and
    /// `Projection::Ids`.
    #[inline]
    pub fn observe_mainline_id_board(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        game: GameId,
        ply: u32,
    ) -> Result<()> {
        debug_assert!(!self.plan.terminal && self.plan.projection == Projection::Ids);
        let reuse = !self.variations && self.plan.has_material_bounds();
        if !self.variations && !self.plan.terminal && self.plan.projection == Projection::Ids {
            self.observe_id_board(board, labels, ply, reuse);
            return Ok(());
        }
        self.observe_impl(
            board,
            labels,
            OccurrenceRef {
                game,
                variation: &[],
                ply,
                next: None,
            },
            reuse,
            true,
        )
    }
    /// Mainline ID observation with a fused stop decision. The result
    /// corresponds to the current endpoint, not a look-ahead ply.
    #[inline]
    pub fn observe_mainline_id_board_and_stop(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        game: GameId,
        ply: u32,
    ) -> Result<bool> {
        self.observe_mainline_id_board(board, labels, game, ply)?;
        Ok(self.stop_after_observe(labels, ply, false))
    }
    /// Advance material and exact reachability epochs from the pre-move board
    /// and move word when driving [`Self::observe_mainline_id_board`].
    #[inline]
    pub fn advance_move(&mut self, before: &Board, word: u16) {
        if !self.variations {
            if self.plan.has_material_bounds() {
                self.material_epochs.advance(before, word);
            }
            if self.plan.has_exact_bounds {
                self.exact_recheck = reach_transition_changes(before, word);
            }
        }
    }
    /// Post-move callback counterpart of advance_move for mainline ID
    /// observation. The event must belong to the next contiguous transition.
    /// Observe ply zero separately; do not use this to bypass validation,
    /// terminal evaluation, cache requirements or variation traversal.
    #[inline]
    pub fn advance_event(&mut self, event: MoveEvent) {
        if !self.variations {
            if self.plan.has_material_bounds() {
                self.material_epochs.advance_event(event);
            }
            if self.plan.has_exact_bounds {
                self.exact_recheck = event_changes(event).1;
            }
        }
    }
    #[inline]
    fn check_exact_epoch(&mut self, board: &Board, native: bool) -> bool {
        if native && !self.variations && self.plan.has_exact_bounds {
            let rights = board.castling_rights();
            let check = self.exact_recheck || self.exact_rights != rights;
            self.exact_rights = rights;
            // Without a subsequent advance_move, no unchanged epoch is assumed.
            self.exact_recheck = true;
            check
        } else {
            false
        }
    }
    #[inline]
    fn observe_id_board(&mut self, board: &Board, labels: MoveLabels, ply: u32, reuse: bool) {
        let check_exact = self.check_exact_epoch(board, true);
        let mut active = self.active_mask();
        while active != 0 {
            let i = active.trailing_zeros() as usize;
            let bit = 1u64 << i;
            active &= active - 1;
            let c = &self.plan.clauses[i];
            let label = labels.at(ply, c.window.numbering());
            let matched = label >= u32::from(c.window.first())
                && label <= u32::from(c.window.last())
                && if reuse {
                    c.board
                        .holds_cached(board, &mut self.material_cache[i], self.material_epochs)
                } else {
                    c.board.holds(board)
                };
            if !matched
                && if reuse {
                    c.board.future_impossible_cached(
                        board,
                        &mut self.material_cache[i],
                        self.material_epochs,
                        check_exact,
                    )
                } else {
                    c.board.future_impossible_impl(board, check_exact)
                }
            {
                self.impossible |= bit;
            }
            let hit = if c.window.length() == 1 {
                matched
            } else {
                self.runs[i]
                    .observe(c.window, ply, label, matched)
                    .is_some()
            };
            if hit {
                self.found |= bit;
            }
        }
    }
    fn observe_impl(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
        reuse: bool,
        native: bool,
    ) -> Result<()> {
        if !endpoint.well_formed() || endpoint.variation.len() > 256 {
            return Err(QueryError::Invalid("occurrence identity"));
        }
        if self.plan.terminal && endpoint.variation.is_empty() && endpoint.next.is_none() {
            use chessdb::metadata::Ending;
            self.ending = Some(match (board.in_check(), board.count_legal_moves() == 0) {
                (true, true) => Ending::Mate,
                (true, false) => Ending::Check,
                (false, true) => Ending::Stalemate,
                (false, false) => Ending::Other,
            });
        }
        if native
            && !self.variations
            && !self.plan.terminal
            && self.plan.projection == Projection::Ids
            && endpoint.variation.is_empty()
        {
            self.observe_id_board(board, labels, endpoint.ply, reuse);
            return Ok(());
        }
        let check_exact = self.check_exact_epoch(board, native);
        let mut active = self.active_mask();
        if !endpoint.variation.is_empty() {
            active &= self.plan.all_variation_mask;
        }
        while active != 0 {
            let i = active.trailing_zeros() as usize;
            let bit = 1u64 << i;
            active &= active - 1;
            let clause = &self.plan.clauses[i];
            let label = labels.at(endpoint.ply, clause.window.numbering());
            let matched = label >= u32::from(clause.window.first())
                && label <= u32::from(clause.window.last())
                && if reuse {
                    clause.board.holds_cached(
                        board,
                        &mut self.material_cache[i],
                        self.material_epochs,
                    )
                } else {
                    clause.board.holds(board)
                };
            // Initial qualification deliberately enables persistent bounds
            // only for mainline-only plans. No branch checkpoint can carry
            // impossibility across a sibling or an earlier anchor.
            if !matched
                && !self.variations
                && if reuse {
                    clause.board.future_impossible_cached(
                        board,
                        &mut self.material_cache[i],
                        self.material_epochs,
                        check_exact,
                    )
                } else {
                    clause.board.future_impossible_impl(board, check_exact)
                }
            {
                self.impossible |= bit;
            }
            if let Some(start) = self.runs[i].observe(clause.window, endpoint.ply, label, matched) {
                self.hit(i, endpoint, start)?;
            }
        }
        Ok(())
    }
    /// The parent board was already counted in its prefix run. A branch
    /// root gets its distinct outgoing edge witness without counting that
    /// board a second time or extending the persistence run.
    pub fn branch_root(&mut self, endpoint: OccurrenceRef<'_>) -> Result<()> {
        if endpoint.variation.is_empty()
            || !endpoint.well_formed()
            || endpoint.variation.len() > 256
        {
            return Err(QueryError::Invalid("branch root identity"));
        }
        for i in 0..self.plan.clauses.len() {
            let clause = &self.plan.clauses[i];
            if clause.window.scope() == VariationScope::Mainline {
                continue;
            }
            let run = self.runs[i];
            if let Some(start) = run.witness_at(clause.window, endpoint.ply) {
                self.hit(i, endpoint, start)?;
            }
        }
        Ok(())
    }
    fn hit(&mut self, i: usize, endpoint: OccurrenceRef<'_>, start: u32) -> Result<()> {
        let positive = self.plan.clauses[i].positive;
        let old = if positive
            && self.plan.projection == Projection::FirstWitnessPerClause
            && self.found & (1u64 << i) != 0
        {
            self.witnesses.iter().position(|w| w.clause == i as u32)
        } else {
            None
        };
        let replace = old.filter(|&index| {
            let w = &self.witnesses[index];
            (endpoint.variation, endpoint.ply, endpoint.next)
                < (w.variation.as_slice(), w.ply, w.next)
        });
        let save = positive
            && match self.plan.projection {
                Projection::Ids => false,
                Projection::FirstWitnessPerClause => {
                    self.found & (1u64 << i) == 0 || replace.is_some()
                }
                Projection::AllWitnesses => true,
                _ => return Err(QueryError::Unsupported("witness projection")),
            };
        if save {
            let bytes = std::mem::size_of::<Witness>() + endpoint.variation.len() * 4;
            self.witness_bytes = self
                .witness_bytes
                .checked_add(bytes)
                .ok_or(QueryError::ResourceLimit)?;
            if self.witness_bytes > MAX_WITNESS_BYTES {
                return Err(QueryError::ResourceLimit);
            }
            if let Some(index) = replace {
                let old = self.witnesses.swap_remove(index);
                self.witness_bytes -= std::mem::size_of::<Witness>() + old.variation.len() * 4;
            }
            self.witnesses.push(Witness {
                clause: i as u32,
                game: endpoint.game,
                variation: endpoint.variation.to_vec(),
                ply: endpoint.ply,
                next: endpoint.next,
                start_ply: start,
            });
        }
        self.found |= 1u64 << i;
        Ok(())
    }
    /// Call only after traversing all eligible branches or proving
    /// decided(). Evidence is returned only for selected records. Positive
    /// polarity existential leaves have witnesses; negative conclusions do
    /// not. All matching positive leaves are reported, not a minimal proof.
    pub fn finish(
        &mut self,
        view: &impl EvaluationView,
        scratch: &mut String,
    ) -> Result<(Truth, &[Witness])> {
        let value = self.plan.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Annotation(a) => view.annotation(a, scratch),
            ReplayOp::Exists(i) => Ok(Truth::known(self.found & (1u64 << *i) != 0)),
            ReplayOp::Terminal(e) => {
                self.ending
                    .map(|v| Truth::known(v == *e))
                    .ok_or(QueryError::Backend(
                        "terminal classification was not supplied",
                    ))
            }
        })?;
        if value == Truth::Yes {
            self.witnesses.sort_unstable_by(|a, b| {
                (&a.variation, a.ply, a.next, a.clause).cmp(&(
                    &b.variation,
                    b.ply,
                    b.next,
                    b.clause,
                ))
            });
        }
        Ok((
            value,
            if value == Truth::Yes {
                &self.witnesses
            } else {
                &[]
            },
        ))
    }
}

pub struct ExplorerCollector<'a> {
    metadata: CompiledMetadata,
    output: ExplorerOutput,
    page: RankedPage<'a, ExplorerRow>,
    continuations: BTreeMap<Option<u16>, ExplorerStats>,
}
impl<'a> ExplorerCollector<'a> {
    pub fn new(
        snapshot: Snapshot,
        query: &'a Query,
        target: &'a ExactPosition,
        request: &'a PageRequest,
        caps: &impl Capabilities,
    ) -> Result<Self> {
        Self::new_mode(
            snapshot,
            query,
            target,
            request,
            caps,
            ExplorerOutput::Combined,
        )
    }
    pub fn new_mode(
        snapshot: Snapshot,
        query: &'a Query,
        target: &'a ExactPosition,
        request: &'a PageRequest,
        caps: &impl Capabilities,
        output: ExplorerOutput,
    ) -> Result<Self> {
        let metadata = CompiledMetadata::new(query, caps)?;
        if output.aggregates() {
            for f in [
                Field::Score,
                Field::Rating(PlayerSide::White, RatingKind::ELO),
                Field::Rating(PlayerSide::Black, RatingKind::ELO),
            ] {
                if !caps.field(f) {
                    return Err(QueryError::Unsupported("explorer facts"));
                }
            }
        }
        Ok(Self {
            metadata,
            output,
            page: RankedPage::new(snapshot, query, request, Some(target))?,
            continuations: BTreeMap::new(),
        })
    }
    pub fn matches_header(&self, view: &impl MetadataView, scratch: &mut String) -> Result<bool> {
        Ok(self.metadata.evaluate(view, scratch)? == Truth::Yes)
    }
    /// Native adapter calls this exactly once for a qualifying record's
    /// first mainline occurrence. No partial result is delivered on error.
    #[inline(always)]
    pub fn push(
        &mut self,
        id: GameId,
        ply: u32,
        next: Option<u16>,
        view: &impl MetadataView,
    ) -> Result<()> {
        match self.output {
            ExplorerOutput::Rows => self.push_rank(id, ply, next, view),
            ExplorerOutput::Statistics => {
                self.continuations.entry(next).or_default().observe(view)?;
                add(&mut self.page.total, 1)
            }
            ExplorerOutput::Combined => {
                self.continuations.entry(next).or_default().observe(view)?;
                self.push_rank(id, ply, next, view)
            }
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        self.output == ExplorerOutput::Rows && self.page.ordered_id_complete()
    }
    pub fn ordered_resume_after(&self) -> Option<GameId> {
        if self.output == ExplorerOutput::Rows {
            self.page.ordered_resume_after()
        } else {
            None
        }
    }
    /// Diagnostic only: same aggregate and rank operations as push(),
    /// measured separately. Per-record clock overhead is not removed.
    pub fn push_profiled(
        &mut self,
        id: GameId,
        ply: u32,
        next: Option<u16>,
        view: &impl MetadataView,
    ) -> Result<[u64; 2]> {
        let t = std::time::Instant::now();
        self.continuations.entry(next).or_default().observe(view)?;
        let aggregate = t.elapsed().as_nanos() as u64;
        let t = std::time::Instant::now();
        self.push_rank(id, ply, next, view)?;
        Ok([aggregate, t.elapsed().as_nanos() as u64])
    }
    #[inline(always)]
    fn push_rank(
        &mut self,
        id: GameId,
        ply: u32,
        next: Option<u16>,
        view: &impl MetadataView,
    ) -> Result<()> {
        if self.page.limit == 0 {
            return add(&mut self.page.total, 1);
        }
        self.page
            .push_ranked(self.page.sort.key(id, view)?, ExplorerRow { id, ply, next })
    }
    pub fn finish(self) -> Result<ExplorerPage> {
        let snapshot = self.page.prepared.snapshot();
        let total = self.page.total;
        let (page, rows) = self.page.finish()?;
        Ok(ExplorerPage {
            rows,
            snapshot,
            total,
            continuations: self.continuations,
            page,
        })
    }
}

/// Reusable owned prepared-opening storage in strictly ascending `GameId` order.
///
/// Drivers remain free to implement [`chessdb::read::PreparedOpeningExplorer`]
/// with native postings or wrap this checked container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedOpeningRows {
    snapshot: Snapshot,
    selection: Query,
    target: ExactPosition,
    rows: Vec<ExplorerRow>,
    retained_bytes: usize,
}
impl chessdb::read::PreparedOpening for PreparedOpeningRows {
    fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    fn selection(&self) -> &Query {
        &self.selection
    }
    fn target(&self) -> &ExactPosition {
        &self.target
    }
    fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }
}
impl PreparedOpeningRows {
    pub fn rows_slice(&self) -> &[ExplorerRow] {
        &self.rows
    }
    #[inline]
    pub fn validate_snapshot(&self, snapshot: Snapshot) -> Result<()> {
        if self.snapshot != snapshot {
            return Err(QueryError::StaleCursor);
        }
        Ok(())
    }
    #[inline]
    pub fn matches_selection(&self, query: &Query, target: &ExactPosition) -> bool {
        &self.target == target
            && self.selection.expression() == query.expression()
            && self.selection.eligibility() == query.eligibility()
            && self.selection.projection() == query.projection()
            && self.selection.required_annotation_inventory()
                == query.required_annotation_inventory()
            && self.selection.state() == query.state()
    }
    pub fn validate_request(
        &self,
        snapshot: Snapshot,
        query: &Query,
        target: &ExactPosition,
    ) -> Result<()> {
        self.validate_snapshot(snapshot)?;
        if !self.matches_selection(query, target) {
            return Err(QueryError::CursorQueryMismatch);
        }
        Ok(())
    }
    pub fn count(&self, snapshot: Snapshot, cancel: Cancellation<'_>) -> Result<u64> {
        cancel.check()?;
        self.validate_snapshot(snapshot)?;
        Ok(self.rows.len() as u64)
    }
    pub fn statistics(
        &self,
        snapshot: Snapshot,
        caps: &impl Capabilities,
        cancel: Cancellation<'_>,
        mut observe_id: impl FnMut(GameId, &mut ExplorerStats) -> Result<()>,
    ) -> Result<OpeningStatistics> {
        cancel.check()?;
        self.validate_snapshot(snapshot)?;
        for f in [
            Field::Score,
            Field::Rating(PlayerSide::White, RatingKind::ELO),
            Field::Rating(PlayerSide::Black, RatingKind::ELO),
        ] {
            if !caps.field(f) {
                return Err(QueryError::Unsupported("explorer facts"));
            }
        }
        let mut continuations: BTreeMap<Option<u16>, ExplorerStats> = BTreeMap::new();
        for (idx, row) in self.rows.iter().enumerate() {
            if idx & 1023 == 0 {
                cancel.check()?;
            }
            observe_id(row.id, continuations.entry(row.next).or_default())?;
        }
        Ok(OpeningStatistics {
            snapshot: self.snapshot,
            selection: self.selection.clone(),
            target: self.target.clone(),
            continuations,
            total: self.rows.len() as u64,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn rows(
        &self,
        snapshot: Snapshot,
        query: &Query,
        target: &ExactPosition,
        request: &PageRequest,
        caps: &impl Capabilities,
        cancel: Cancellation<'_>,
        mut key_for: impl FnMut(GameId, Sort) -> Result<SortKey>,
    ) -> Result<OpeningRows> {
        cancel.check()?;
        self.validate_request(snapshot, query, target)?;
        validate_capabilities(query, caps)?;
        if request.is_count_only() {
            request.validated_boundary(snapshot, query, Some(target))?;
            return Ok(OpeningRows {
                snapshot,
                rows: Vec::new(),
                page: Page {
                    ids: Vec::new(),
                    next: None,
                    exact_total: Some(self.rows.len() as u64),
                },
            });
        }
        if query.sort() == Sort::Id {
            let prepared = request.prepare(snapshot, query, Some(target))?;
            let start = match prepared.boundary() {
                Some(after) => self.rows.partition_point(|r| r.id <= after.id()),
                None => 0,
            };
            let end = start.saturating_add(request.limit()).min(self.rows.len());
            let more = end < self.rows.len();
            let slice = &self.rows[start..end];
            let page = prepared.finish_ordered(
                slice.iter().map(|r| SortKey::by_id(r.id)),
                more,
                request.wants_total().then_some(self.rows.len() as u64),
            )?;
            return Ok(OpeningRows {
                snapshot,
                rows: slice.to_vec(),
                page,
            });
        }
        let mut ranked = RankedPage::new(snapshot, query, request, Some(target))?;
        for (idx, row) in self.rows.iter().enumerate() {
            if idx & 1023 == 0 {
                cancel.check()?;
            }
            let key = key_for(row.id, query.sort())?;
            ranked.push_ranked(key, row.clone())?;
        }
        let (page, rows) = ranked.finish()?;
        Ok(OpeningRows {
            snapshot,
            rows,
            page,
        })
    }
}

/// Checked builder enforcing [`chessdb::read::OpeningPreparationLimits`] across
/// retained capacity, reallocation peak working memory, and match count.
pub struct PreparedOpeningRowsBuilder {
    snapshot: Snapshot,
    selection: Query,
    target: ExactPosition,
    limits: chessdb::read::OpeningPreparationLimits,
    base_bytes: usize,
    rows: Vec<ExplorerRow>,
    last_id: Option<GameId>,
}
impl PreparedOpeningRowsBuilder {
    pub fn new(
        snapshot: Snapshot,
        query: &Query,
        target: &ExactPosition,
        limits: chessdb::read::OpeningPreparationLimits,
    ) -> Result<Self> {
        let selection = query.clone().with_sort(Sort::Id);
        selection.validate()?;
        if selection.projection() != Projection::Ids {
            return Err(QueryError::Unsupported("opening explorer projection"));
        }
        let base_bytes = std::mem::size_of::<PreparedOpeningRows>();
        if base_bytes > limits.max_retained_bytes || base_bytes > limits.max_working_bytes {
            return Err(QueryError::ResourceLimit);
        }
        Ok(Self {
            snapshot,
            selection,
            target: target.clone(),
            limits,
            base_bytes,
            rows: Vec::new(),
            last_id: None,
        })
    }
    pub fn with_metadata(
        snapshot: Snapshot,
        query: &Query,
        target: &ExactPosition,
        limits: chessdb::read::OpeningPreparationLimits,
        caps: &impl Capabilities,
    ) -> Result<(Self, CompiledMetadata)> {
        let builder = Self::new(snapshot, query, target, limits)?;
        let metadata = CompiledMetadata::new(&builder.selection, caps)?;
        Ok((builder, metadata))
    }
    pub fn selection(&self) -> &Query {
        &self.selection
    }
    #[inline]
    pub fn push(&mut self, row: ExplorerRow) -> Result<()> {
        if self.last_id.is_some_and(|prev| row.id <= prev) {
            return Err(QueryError::Invalid(
                "prepared opening rows must be strictly ascending",
            ));
        }
        if (self.rows.len() as u64) >= self.limits.max_matches {
            return Err(QueryError::ResourceLimit);
        }
        if self.rows.len() == self.rows.capacity() {
            let elem = std::mem::size_of::<ExplorerRow>();
            let old_cap = self.rows.capacity();
            let old_bytes = old_cap.saturating_mul(elem);
            let max_by_retained = (self.limits.max_retained_bytes - self.base_bytes) / elem;
            let max_by_working =
                (self.limits.max_working_bytes - self.base_bytes).saturating_sub(old_bytes) / elem;
            let max_by_matches = usize::try_from(self.limits.max_matches).unwrap_or(usize::MAX);
            let max_allowed = max_by_retained.min(max_by_working).min(max_by_matches);
            if max_allowed <= old_cap {
                return Err(QueryError::ResourceLimit);
            }
            let desired = if old_cap == 0 {
                64
            } else {
                old_cap.saturating_mul(2)
            };
            let target_cap = desired.min(max_allowed).max(old_cap + 1);
            self.rows
                .try_reserve_exact(target_cap - old_cap)
                .map_err(|_| QueryError::ResourceLimit)?;
        }
        self.last_id = Some(row.id);
        self.rows.push(row);
        Ok(())
    }
    pub fn finish(self) -> PreparedOpeningRows {
        let retained_bytes =
            self.base_bytes + self.rows.capacity() * std::mem::size_of::<ExplorerRow>();
        PreparedOpeningRows {
            snapshot: self.snapshot,
            selection: self.selection,
            target: self.target,
            rows: self.rows,
            retained_bytes,
        }
    }
}
#[cfg(test)]
fn date_matches(value: PartialDate, range: DateRange) -> Result<Truth> {
    chessdb::metadata::CompiledDateRange::new(range)?.evaluate(Fact::Value(value))
}
#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::text::TextMatch;
    #[test]
    fn exact_match_count_is_checked() {
        let mut count = MatchCount::default();
        count.observe().unwrap();
        assert_eq!(count.total(), 1);
        let mut limit = MatchCount(u64::MAX);
        assert_eq!(limit.observe(), Err(QueryError::ResourceLimit));
        assert_eq!(limit.total(), u64::MAX);
    }
    #[test]
    fn required_annotation_inventory_is_enforced_before_execution() {
        use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
        let query = Query::new(Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Any,
        ))))
        .with_annotation_inventory(Inventory::NativeSource);
        assert!(matches!(
            ReplayPlan::new(&query, &Caps),
            Err(QueryError::Unsupported("required annotation inventory"))
        ));
        assert!(
            Query::new(Expr::True)
                .with_annotation_inventory(Inventory::StoredLogical)
                .validate()
                .is_err()
        );
        assert!(
            query
                .clone()
                .with_annotation_inventory(Inventory::Unspecified)
                .validate()
                .is_err()
        );
    }
    #[test]
    fn explicit_inventory_override_is_authoritative_in_replay_compilation() {
        use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
        struct NativeInventory;
        impl Capabilities for NativeInventory {
            fn field(&self, _: Field) -> bool {
                true
            }
            fn eligibility(&self, _: Eligibility) -> bool {
                true
            }
            fn sort(&self, _: Sort) -> bool {
                true
            }
            fn record_atom(&self, _: &RecordAtom) -> bool {
                true
            }
            fn projection(&self, _: Projection) -> bool {
                true
            }
            fn board_atom(&self, _: &BoardAtom) -> bool {
                true
            }
            fn supports_annotation_inventory(&self, _: &Predicate, i: Inventory) -> bool {
                i == Inventory::NativeSource
            }
        }
        let query = Query::new(Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Any,
        ))));
        assert!(ReplayPlan::new(&query, &NativeInventory).is_err());
        assert!(
            ReplayPlan::new(
                &query
                    .clone()
                    .with_annotation_inventory(Inventory::NativeSource),
                &NativeInventory
            )
            .is_ok()
        );
        assert!(
            ReplayPlan::new(
                &query.with_annotation_inventory(Inventory::StoredLogical),
                &NativeInventory
            )
            .is_err()
        );
    }
    #[test]
    fn capabilities_are_fail_closed_under_boolean_short_circuit() {
        struct MetadataOnly;
        impl Capabilities for MetadataOnly {
            fn field(&self, _: Field) -> bool {
                true
            }
            fn eligibility(&self, _: Eligibility) -> bool {
                true
            }
            fn sort(&self, _: Sort) -> bool {
                true
            }
            fn record_atom(&self, a: &RecordAtom) -> bool {
                matches!(a, RecordAtom::Metadata(_))
            }
            fn projection(&self, p: Projection) -> bool {
                p == Projection::Ids
            }
        }
        let w = Window::new(1, 2, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let ex = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::True, w).unwrap(),
        ));
        for expr in [
            Expr::True.or(ex.clone()),
            Expr::False.and(ex.clone()),
            ex.negate(),
        ] {
            assert!(matches!(
                ReplayPlan::new(&Query::new(expr), &MetadataOnly),
                Err(QueryError::Unsupported(_))
            ));
        }
        assert!(ReplayPlan::new(&Query::new(Expr::True), &MetadataOnly).is_ok());
        assert!(
            ReplayPlan::new(
                &Query::new(Expr::True).with_projection(Projection::AllWitnesses),
                &MetadataOnly
            )
            .is_err()
        );
    }
    struct Caps;
    struct MainlineCaps;
    impl Capabilities for MainlineCaps {
        fn field(&self, f: Field) -> bool {
            Caps.field(f)
        }
        fn eligibility(&self, e: Eligibility) -> bool {
            Caps.eligibility(e)
        }
        fn sort(&self, s: Sort) -> bool {
            Caps.sort(s)
        }
        fn variation_scope(&self, scope: VariationScope) -> bool {
            scope == VariationScope::Mainline
        }
        fn record_atom(&self, a: &RecordAtom) -> bool {
            Caps.record_atom(a)
        }
        fn board_atom(&self, b: &BoardAtom) -> bool {
            Caps.board_atom(b)
        }
        fn projection(&self, p: Projection) -> bool {
            Caps.projection(p)
        }
    }
    impl Capabilities for Caps {
        fn eco_scheme(&self, _: EcoScheme) -> bool {
            true
        }
        fn variation_scope(&self, _: VariationScope) -> bool {
            true
        }
        fn record_atom(&self, _: &RecordAtom) -> bool {
            true
        }
        fn board_atom(&self, _: &BoardAtom) -> bool {
            true
        }
        fn projection(&self, _: Projection) -> bool {
            true
        }

        fn field(&self, f: Field) -> bool {
            f != Field::Text(TextField::Round)
        }
        fn eligibility(&self, s: Eligibility) -> bool {
            s != Eligibility::GuidingTexts
        }
        fn sort(&self, _: Sort) -> bool {
            true
        }
    }
    struct View<'a> {
        event: Fact<&'a str>,
        site: Fact<&'a str>,
        year: Fact<u32>,
    }
    impl EvaluationView for View<'_> {}
    impl MetadataView for View<'_> {
        fn text(&self, f: TextField) -> Fact<&str> {
            match f {
                TextField::Event => self.event,
                TextField::Site => self.site,
                _ => Fact::Missing,
            }
        }
        fn number(&self, f: NumberField) -> Fact<u32> {
            if f == NumberField::Year {
                self.year
            } else {
                Fact::Missing
            }
        }
    }
    fn text(f: TextField, v: &str) -> Expr<RecordAtom> {
        Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
            field: f,
            mode: TextMatch::Exact,
            value: v.into(),
        }))
    }
    fn missing(f: Field) -> Expr<RecordAtom> {
        Expr::atom(RecordAtom::Metadata(MetadataAtom::Missing(f)))
    }
    fn exact_atom(board: &Board) -> Expr<BoardAtom> {
        Expr::atom(BoardAtom::Exact(ExactPosition::from_board(board)))
    }

    fn exact_play(board: &mut Board, from: u8, to: u8) -> u16 {
        let mv = board
            .legal_moves()
            .into_iter()
            .find(|m| m.from().index() as u8 == from && m.to().index() as u8 == to)
            .unwrap();
        board.play_checkered(mv).unwrap();
        mv.word()
    }

    #[test]
    fn validated_events_match_special_move_probe_and_kernel_outcomes() {
        use gigachess::{Move, fen::parse_fen};
        let starts = [
            Board::startpos(),
            parse_fen("4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 22").unwrap(),
            parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 17").unwrap(),
            parse_fen("4k3/8/8/8/8/8/8/5KR1 w G - 12 40").unwrap(),
            parse_fen("4k3/8/8/8/8/8/8/2RK4 w C - 12 40").unwrap(),
        ];
        let mut special = [false; 4];
        for start in starts {
            let mut moves = start.legal_moves().into_iter().collect::<Vec<_>>();
            let mut passed = start;
            if passed.play_checkered(Move::NULL).is_ok() {
                moves.push(Move::NULL);
            }
            for mv in moves {
                let mut after = start;
                after.play_checkered(mv).unwrap();
                let ev = MoveEvent::from_validated(&start, mv).unwrap();
                match ev.action {
                    MoveAction::Null => special[0] = true,
                    MoveAction::Piece {
                        mover,
                        resulting_role,
                        captured,
                        castle_rook,
                        ..
                    } => {
                        special[1] |= mover.role != resulting_role;
                        special[2] |= captured.is_some_and(|p| mv.to().index() != p.square.index());
                        special[3] |= castle_rook.is_some();
                    }
                }
                let mut a = MaterialEpochs::default();
                let mut b = MaterialEpochs::default();
                a.advance(&start, mv.word());
                b.advance_event(ev);
                assert_eq!((a.counts, a.pawns), (b.counts, b.pawns));
                let identity = ExactPosition::from_board(&after);
                let probe = ExactPositionProbe::new(&identity);
                let (mut pre, mut post) = (probe.state(), probe.state());
                assert_eq!(pre.observe_board(&start), post.observe_board(&start));
                pre.advance_move(&start, mv.word());
                post.advance_event(ev);
                assert_eq!(pre.observe_board(&after), ExactProbeResult::Match);
                assert_eq!(post.observe_board(&after), ExactProbeResult::Match);
                let w = Window::new(1, 100, 1, MoveNumbering::Relative, VariationScope::Mainline)
                    .unwrap();
                let q = Query::new(Expr::atom(RecordAtom::Exists(
                    PositionSearch::new(Expr::atom(BoardAtom::Exact(identity)), w).unwrap(),
                )));
                let plan = ReplayPlan::new(&q, &Caps).unwrap();
                let k = plan.mainline_kernel().unwrap();
                let (mut pre, mut post) = (k.state(&start), k.state(&start));
                pre.observe_board(&start, 0);
                post.observe_board(&start, 0);
                pre.advance_move(&start, mv.word());
                post.advance_event(ev);
                pre.observe_board(&after, 1);
                post.observe_board(&after, 1);
                assert_eq!((pre.done(), pre.found()), (post.done(), post.found()));
                assert!(post.found());
            }
        }
        assert_eq!(special, [true; 4], "all four special transitions exercised");
    }

    #[test]
    fn validated_events_preserve_transition_epochs() {
        use gigachess::Move;
        let mut seed = 0x219cafedb991a307u64;
        for _ in 0..64 {
            let mut board = Board::startpos();
            let mut a = MaterialEpochs::default();
            let mut b = MaterialEpochs::default();
            for _ in 0..96 {
                let moves = board.legal_moves();
                if moves.is_empty() {
                    break;
                }
                for mv in moves.iter().copied() {
                    let ev = MoveEvent::from_validated(&board, mv).unwrap();
                    assert_eq!(
                        reach_transition_changes(&board, mv.word()),
                        event_changes(ev).1
                    );
                    let mut x = a;
                    let mut y = b;
                    x.advance(&board, mv.word());
                    y.advance_event(ev);
                    assert_eq!((x.counts, x.pawns), (y.counts, y.pawns));
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let mv: Move = moves[(seed as usize) % moves.len()];
                let ev = MoveEvent::from_validated(&board, mv).unwrap();
                a.advance(&board, mv.word());
                b.advance_event(ev);
                board.play_checkered(mv).unwrap();
                assert_eq!((a.counts, a.pawns), (b.counts, b.pawns));
            }
        }
    }

    #[test]
    fn first_occurrence_probe_preserves_root_terminal_and_irreversible_suffixes() {
        use ExactProbeResult::*;
        let start = Board::startpos();
        let mut e4 = start;
        let e4_word = exact_play(&mut e4, 12, 28);
        let mut d4 = start;
        let d4_word = exact_play(&mut d4, 11, 27);
        let target = ExactPositionProbe::new(&ExactPosition::from_board(&e4));
        let mut s = target.state();
        assert_eq!(s.observe_board(&start), Continue);
        s.advance_move(&start, e4_word);
        assert_eq!(s.observe_board(&e4), Match);
        let mut s = target.state();
        assert_eq!(s.observe_board(&start), Continue);
        s.advance_move(&start, d4_word);
        assert_eq!(s.observe_board(&d4), Impossible);
        let mut s = target.state();
        assert_eq!(s.observe_board(&start), Continue);
        assert_eq!(s.observe_board(&d4), Impossible);
        let root = ExactPositionProbe::new(&ExactPosition::from_board(&start));
        assert_eq!(root.state().observe_board(&start), Match);
    }

    #[test]
    fn exact_reachability_rejects_d4_after_e4_target_and_preserves_boolean_semantics() {
        let start = Board::startpos();
        let mut e4 = start;
        exact_play(&mut e4, 12, 28);
        let mut d4 = start;
        let d4_word = exact_play(&mut d4, 11, 27);
        let a = exact_atom(&e4);
        let b = exact_atom(&d4);
        assert!(!CompiledBoard::new(&a).unwrap().future_impossible(&start));
        assert!(CompiledBoard::new(&a).unwrap().future_impossible(&d4));
        assert!(
            !CompiledBoard::new(&a.clone().negate())
                .unwrap()
                .future_impossible(&d4)
        );
        assert!(
            !CompiledBoard::new(&a.clone().or(b.clone()))
                .unwrap()
                .future_impossible(&d4)
        );
        assert!(
            CompiledBoard::new(&a.clone().and(b))
                .unwrap()
                .future_impossible(&d4)
        );
        let w = Window::new(1, 40, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let q = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(a, w).unwrap(),
        )));
        let plan = ReplayPlan::new(&q, &Caps).unwrap();
        let mut fast = plan.exact_existence().unwrap().state(&start);
        fast.observe(&start, 0, Some(d4_word));
        assert!(!fast.done());
        fast.observe_board(&d4, 1);
        assert!(fast.done());
        assert!(!fast.found());
    }

    #[test]
    fn exact_reachability_never_prunes_observed_legal_suffixes() {
        let starts = [
            Board::startpos(),
            gigachess::fen::parse_fen("4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 22").unwrap(),
            gigachess::fen::parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 17").unwrap(),
            gigachess::fen::parse_fen("r1k2r2/8/8/8/8/8/8/R1K2R2 w AFaf - 2 20").unwrap(),
        ];
        let mut rng = 0x9e3779b97f4a7c15u64;
        for start in starts {
            for _ in 0..12 {
                let mut board = start;
                let mut line = vec![(board, None)];
                for _ in 0..40 {
                    let moves = board.legal_moves();
                    if moves.is_empty() {
                        break;
                    }
                    rng ^= rng << 13;
                    rng ^= rng >> 7;
                    rng ^= rng << 17;
                    let mv = moves.get(rng as usize % moves.len()).copied().unwrap();
                    line.last_mut().unwrap().1 = Some(mv.word());
                    board.play_checkered(mv).unwrap();
                    line.push((board, None));
                }
                for (target_ply, (target, _)) in line.iter().enumerate() {
                    let atom = exact_atom(target);
                    let compiled = CompiledBoard::new(&atom).unwrap();
                    for (prefix, _) in &line[..=target_ply] {
                        assert!(!compiled.future_impossible(prefix));
                    }
                    for numbering in [MoveNumbering::Relative, MoveNumbering::Fen] {
                        for length in [1, 2] {
                            let w =
                                Window::new(1, 100, length, numbering, VariationScope::Mainline)
                                    .unwrap();
                            let q = Query::new(Expr::atom(RecordAtom::Exists(
                                PositionSearch::new(atom.clone(), w).unwrap(),
                            )));
                            let plan = ReplayPlan::new(&q, &Caps).unwrap();
                            let mut fast = plan.exact_existence().unwrap().state(&start);
                            let labels = MoveLabels::new(&start);
                            let mut reference = Persistence::default();
                            let identity = ExactPosition::from_board(target);
                            let mut expected = false;
                            for (ply, (b, next)) in line.iter().enumerate() {
                                let ply = ply as u32;
                                let label = labels.at(ply, numbering);
                                expected |= reference
                                    .observe(w, ply, label, identity.holds(b))
                                    .is_some();
                                fast.observe(b, ply, *next);
                            }
                            assert_eq!(fast.found(), expected);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn exact_reachability_preserves_sibling_and_witness_identity() {
        let start = Board::startpos();
        let mut e4 = start;
        let e4_word = exact_play(&mut e4, 12, 28);
        let mut d4 = start;
        let d4_word = exact_play(&mut d4, 11, 27);
        let w = Window::new(
            1,
            40,
            1,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let q = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(exact_atom(&e4), w).unwrap(),
        )))
        .with_projection(Projection::AllWitnesses);
        let plan = ReplayPlan::new(&q, &Caps).unwrap();
        let labels = MoveLabels::new(&start);
        let mut state = plan.state();
        state
            .observe_native(
                &start,
                labels,
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: Some(d4_word),
                },
            )
            .unwrap();
        let mut prefix = Vec::new();
        state.save_prefix(&mut prefix);
        state
            .observe_native(
                &d4,
                labels,
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 1,
                    next: None,
                },
            )
            .unwrap();
        assert!(!state.decided());
        state.restore_prefix(&prefix).unwrap();
        state
            .branch_root(OccurrenceRef {
                game: GameId(1),
                variation: &[0, 0],
                ply: 0,
                next: Some(e4_word),
            })
            .unwrap();
        state
            .observe_native(
                &e4,
                labels,
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[0, 0],
                    ply: 1,
                    next: None,
                },
            )
            .unwrap();
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        let (truth, hits) = state.finish(&view, &mut String::new()).unwrap();
        assert_eq!(truth, Truth::Yes);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].variation, vec![0, 0]);
        assert_eq!(hits[0].ply, 1);
    }

    #[test]
    fn exact_reachability_special_moves_are_conservative() {
        let ep = gigachess::fen::parse_fen("4k3/P7/8/3pP3/8/8/8/4K3 w - d6 0 22").unwrap();
        let mut after_ep = ep;
        exact_play(&mut after_ep, 36, 43);
        assert!(
            !CompiledBoard::new(&exact_atom(&after_ep))
                .unwrap()
                .future_impossible(&ep)
        );
        assert!(
            CompiledBoard::new(&exact_atom(&ep))
                .unwrap()
                .future_impossible(&after_ep)
        );
        let promo = gigachess::fen::parse_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        for mv in promo
            .legal_moves()
            .into_iter()
            .filter(|m| m.promotion().is_some())
        {
            let mut target = promo;
            target.play_checkered(mv).unwrap();
            assert!(
                !CompiledBoard::new(&exact_atom(&target))
                    .unwrap()
                    .future_impossible(&promo)
            );
            assert!(
                CompiledBoard::new(&exact_atom(&promo))
                    .unwrap()
                    .future_impossible(&target)
            );
        }
        let start = Board::startpos();
        let mut pass = start;
        pass.play_checkered(gigachess::Move::NULL).unwrap();
        assert!(
            !CompiledBoard::new(&exact_atom(&pass))
                .unwrap()
                .future_impossible(&start)
        );
        assert!(
            !CompiledBoard::new(&exact_atom(&start))
                .unwrap()
                .future_impossible(&pass)
        );
        let castle = gigachess::fen::parse_fen("r1k2r2/8/8/8/8/8/8/R1K2R2 w AFaf - 2 20").unwrap();
        let mut next = castle;
        exact_play(&mut next, 2, 1);
        assert!(
            !CompiledBoard::new(&exact_atom(&next))
                .unwrap()
                .future_impossible(&castle)
        );
        assert!(
            CompiledBoard::new(&exact_atom(&castle))
                .unwrap()
                .future_impossible(&next)
        );
    }

    #[test]
    fn exact_reachability_rechecks_quiet_rights_changes_and_preserves_board_only() {
        let start = gigachess::fen::parse_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
        let mut target = start;
        exact_play(&mut target, 0, 8); // target still needs white kingside rights
        let mut other = start;
        let word = exact_play(&mut other, 7, 15); // quiet move loses kingside rights
        assert!(!reach_transition_changes(&start, word));
        let w = Window::new(1, 100, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let q = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(exact_atom(&target), w).unwrap(),
        )));
        let plan = ReplayPlan::new(&q, &Caps).unwrap();
        let mut k = plan.exact_existence().unwrap().state(&start);
        k.observe(&start, 0, Some(word));
        assert!(!k.done());
        k.observe_board(&other, 1);
        assert!(k.done() && !k.found());
        let labels = MoveLabels::new(&start);
        let mut state = plan.state();
        state
            .observe_native(
                &start,
                labels,
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: Some(word),
                },
            )
            .unwrap();
        assert!(!state.decided());
        state
            .observe_native(
                &other,
                labels,
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 1,
                    next: None,
                },
            )
            .unwrap();
        assert!(state.decided());
        state.reset();
        state
            .observe_mainline_id_board(&start, labels, GameId(1), 0)
            .unwrap();
        state
            .observe_mainline_id_board(&other, labels, GameId(1), 1)
            .unwrap();
        assert!(state.decided());
    }

    #[test]
    fn cached_material_leaves_match_uncached_special_transitions() {
        let m = |condition| Expr::atom(BoardAtom::Material(condition));
        let count = m(MaterialCondition {
            white: SideMaterial {
                pawns: Some(Count::exactly(1)),
                ..Default::default()
            },
            ..Default::default()
        });
        let shape = m(MaterialCondition {
            white: SideMaterial {
                pawn_flags: PawnFlags {
                    passed: Some(true),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        });
        let cases = [
            ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", vec![(36, 43)]),
            ("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", vec![(48, 56)]),
            (
                "4k3/8/8/8/8/8/P7/4K2R w K - 0 1",
                vec![(8, 16), (60, 52), (4, 7)],
            ),
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                vec![
                    (6, 21),
                    (62, 45),
                    (21, 6),
                    (45, 62),
                    (12, 28),
                    (51, 35),
                    (28, 35),
                ],
            ),
        ];
        for (fen, line) in cases {
            let mut b = gigachess::fen::parse_fen(fen).unwrap();
            // Include a changing ordinary board leaf to catch accidental
            // reuse of a complete mixed Boolean expression.
            let fragment = Expr::atom(BoardAtom::Exact(ExactPosition::from_board(&b)));
            let e = count.clone().and(fragment).or(shape.clone().negate());
            let compiled = CompiledBoard::new(&e).unwrap();
            let mut cache = vec![MaterialCache::default(); compiled.3];
            let mut epochs = MaterialEpochs::default();
            for (from, to) in line {
                assert_eq!(
                    compiled.holds_cached(&b, &mut cache, epochs),
                    compiled.holds(&b)
                );
                assert_eq!(
                    compiled.future_impossible_cached(&b, &mut cache, epochs, true),
                    compiled.future_impossible(&b)
                );
                let mv = b
                    .legal_moves()
                    .iter()
                    .find(|m| (m.from().index() as u8) == from && (m.to().index() as u8) == to)
                    .copied()
                    .unwrap();
                epochs.advance(&b, mv.word());
                b.play_checkered(mv).unwrap();
            }
            assert_eq!(
                compiled.holds_cached(&b, &mut cache, epochs),
                compiled.holds(&b)
            );
        }
    }

    #[test]
    fn material_pruning_is_conservative_under_boolean_and_promotion() {
        let b = gigachess::fen::parse_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let m = |n| {
            Expr::atom(BoardAtom::Material(MaterialCondition {
                white: SideMaterial {
                    queens: Some(Count::exactly(n)),
                    ..Default::default()
                },
                ..Default::default()
            }))
        };
        assert!(!CompiledBoard::new(&m(1)).unwrap().future_impossible(&b));
        assert!(CompiledBoard::new(&m(2)).unwrap().future_impossible(&b));
        assert!(
            !CompiledBoard::new(&m(2).negate())
                .unwrap()
                .future_impossible(&b)
        );
        assert!(
            !CompiledBoard::new(&m(2).or(m(1)))
                .unwrap()
                .future_impossible(&b)
        );
        assert!(
            CompiledBoard::new(&m(2).and(m(1)))
                .unwrap()
                .future_impossible(&b)
        );
        let w = Window::new(1, 40, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let exists = Expr::atom(RecordAtom::Exists(PositionSearch::new(m(2), w).unwrap()));
        let query = Query::new(exists.negate());
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        state
            .observe(
                &b,
                MoveLabels::new(&b),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: Some(1),
                },
            )
            .unwrap();
        assert!(state.decided());
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        assert_eq!(
            state.finish(&view, &mut String::new()).unwrap().0,
            Truth::Yes
        );
        state.reset();
        assert!(!state.decided());
        let w = Window::new(
            1,
            40,
            1,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let query = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(m(2), w).unwrap(),
        )));
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        state
            .observe(
                &b,
                MoveLabels::new(&b),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: Some(1),
                },
            )
            .unwrap();
        assert!(
            !state.decided(),
            "a shared variation scan must not suppress sibling evidence"
        );
    }

    #[test]
    fn exact_explorer_projection_and_cursor_binding() {
        struct Facts(Option<Score>, Option<u32>, Option<u32>);
        impl EvaluationView for Facts {}
        impl MetadataView for Facts {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, _: NumberField) -> Fact<u32> {
                Fact::Unsupported
            }
            fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
                if kind != RatingKind::ELO {
                    return Fact::Unsupported;
                }
                match side {
                    PlayerSide::White => self.1,
                    PlayerSide::Black => self.2,
                }
                .map_or(Fact::Missing, Fact::Value)
            }
            fn score(&self) -> Fact<Score> {
                self.0.map_or(Fact::Missing, Fact::Value)
            }
        }
        let target = ExactPosition::from_board(&Board::startpos());
        let other = ExactPosition::from_board(
            &gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
        );
        let snap = Snapshot {
            source: [4; 16],
            generation: 2,
        };
        let q = Query::new(Expr::True).with_sort(Sort::WhiteEloDescending);
        let req = PageRequest::new(1).unwrap().with_total();
        let mut e = ExplorerCollector::new(snap, &q, &target, &req, &Caps).unwrap();
        e.push(
            GameId(1),
            0,
            Some(12),
            &Facts(Some(Score::BothLost), Some(2000), None),
        )
        .unwrap();
        e.push(
            GameId(2),
            0,
            Some(12),
            &Facts(Some(Score::WhiteWin), Some(2100), Some(2200)),
        )
        .unwrap();
        e.push(GameId(3), 0, None, &Facts(None, None, Some(2300)))
            .unwrap();
        let p = e.finish().unwrap();
        assert_eq!(p.total, 3);
        assert_eq!(p.page.exact_total, Some(3));
        assert_eq!(p.page.ids, vec![GameId(2)]);
        let v = &p.continuations[&Some(12)];
        assert_eq!(
            (
                v.count,
                v.both_lost,
                v.white_wins,
                v.rating_sum,
                v.rating_count
            ),
            (2, 1, 1, [4100, 2200], [2, 1])
        );
        assert_eq!(p.continuations[&None].unscored, 1);
        let req = PageRequest::new(1).unwrap().after(p.page.next.unwrap());
        assert!(matches!(
            ExplorerCollector::new(snap, &q, &other, &req, &Caps),
            Err(QueryError::CursorQueryMismatch)
        ));
        assert!(matches!(
            PageCollector::new(snap, &q, &req),
            Err(QueryError::CursorQueryMismatch)
        ));
        assert!(matches!(
            ExplorerCollector::new(
                Snapshot {
                    generation: 3,
                    ..snap
                },
                &q,
                &target,
                &req,
                &Caps
            ),
            Err(QueryError::StaleCursor)
        ));
        let mut next = ExplorerCollector::new(snap, &q, &target, &req, &Caps).unwrap();
        next.push(
            GameId(1),
            0,
            Some(12),
            &Facts(Some(Score::BothLost), Some(2000), None),
        )
        .unwrap();
        next.push(
            GameId(2),
            0,
            Some(12),
            &Facts(Some(Score::WhiteWin), Some(2100), Some(2200)),
        )
        .unwrap();
        next.push(GameId(3), 0, None, &Facts(None, None, Some(2300)))
            .unwrap();
        let next = next.finish().unwrap();
        assert_eq!(next.page.ids, vec![GameId(1)]);
        assert_eq!(next.total, p.total);
        assert_eq!(next.continuations, p.continuations);
    }

    #[test]
    fn portable_rating_and_eco_ranges() {
        struct Header(Fact<u32>, Fact<u32>, Fact<EcoCode>);
        impl EvaluationView for Header {}
        impl MetadataView for Header {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, _: NumberField) -> Fact<u32> {
                Fact::Unsupported
            }
            fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
                if kind != RatingKind::ELO {
                    return Fact::Unsupported;
                }
                match side {
                    PlayerSide::White => self.0,
                    PlayerSide::Black => self.1,
                }
            }
            fn eco_code(&self) -> Fact<EcoCode> {
                self.2
            }
        }
        let code = |code, sub: Option<u8>| EcoCode {
            code,
            extension: sub.map(|subdivision| EcoExtension {
                scheme: EcoScheme::ChessBase,
                subdivision,
            }),
        };
        let mean = MetadataAtom::RatingPair {
            relation: RatingRelation::Mean,
            range: Range::at_least(2400),
        };
        let gap = MetadataAtom::RatingPair {
            relation: RatingRelation::WhiteMinusBlack,
            range: Range::new(-2, -2),
        };
        let abs = MetadataAtom::RatingPair {
            relation: RatingRelation::AbsoluteDifference,
            range: Range::new(2, 2),
        };
        let eco = MetadataAtom::EcoRange(EcoRange {
            from: code(120, Some(3)),
            to: code(120, Some(7)),
        });
        let eval = |atom: MetadataAtom, h: &Header, negate: bool| {
            let e = Expr::atom(RecordAtom::Metadata(atom));
            let q = Query::new(if negate { e.negate() } else { e });
            CompiledMetadata::new(&q, &Caps)
                .unwrap()
                .evaluate(h, &mut String::new())
        };
        let h = Header(
            Fact::Value(2399),
            Fact::Value(2400),
            Fact::Value(code(120, None)),
        );
        assert_eq!(eval(mean.clone(), &h, false), Ok(Truth::No));
        assert_eq!(eval(eco.clone(), &h, false), Ok(Truth::Unknown));
        assert_eq!(eval(eco.clone(), &h, true), Ok(Truth::Unknown));
        let h = Header(
            Fact::Value(2399),
            Fact::Value(2401),
            Fact::Value(code(120, Some(3))),
        );
        for a in [mean.clone(), gap, abs, eco.clone()] {
            assert_eq!(eval(a, &h, false), Ok(Truth::Yes));
        }
        let h = Header(
            Fact::Missing,
            Fact::Value(4800),
            Fact::Value(code(120, Some(128))),
        );
        assert_eq!(eval(mean.clone(), &h, true), Ok(Truth::Unknown));
        assert!(matches!(
            eval(eco, &h, false),
            Err(QueryError::Undecodable(_))
        ));
        let h = Header(Fact::Missing, Fact::Undecodable, Fact::Missing);
        assert!(matches!(
            eval(mean.clone(), &h, true),
            Err(QueryError::Undecodable(_))
        ));
        let q = Query::new(Expr::atom(RecordAtom::Metadata(mean)));
        assert!(q.references(Field::Rating(PlayerSide::White, RatingKind::ELO)));
        assert!(q.references(Field::Rating(PlayerSide::Black, RatingKind::ELO)));
        assert!(!q.references(Field::EcoCode));
        struct OneRating;
        impl Capabilities for OneRating {
            fn field(&self, f: Field) -> bool {
                f != Field::Rating(PlayerSide::Black, RatingKind::ELO)
            }
            fn eligibility(&self, _: Eligibility) -> bool {
                true
            }
            fn sort(&self, _: Sort) -> bool {
                true
            }
            fn record_atom(&self, _: &RecordAtom) -> bool {
                true
            }
            fn projection(&self, _: Projection) -> bool {
                true
            }
        }
        assert!(matches!(
            ReplayPlan::new(&q, &OneRating),
            Err(QueryError::Unsupported(_))
        ));
    }
    #[test]
    fn typed_dates_and_scores() {
        let d = |y, m, day| PartialDate {
            year: y,
            month: m,
            day,
        };
        let feb = DateRange {
            from: Some(d(2024, Some(2), Some(1))),
            to: Some(d(2024, Some(2), Some(29))),
        };
        assert_eq!(date_matches(d(2024, Some(2), None), feb), Ok(Truth::Yes));
        assert_eq!(date_matches(d(2024, None, None), feb), Ok(Truth::Unknown));
        assert_eq!(date_matches(d(2024, Some(3), None), feb), Ok(Truth::No));
        assert_eq!(date_fact(Some(2023), Some(2), Some(29)), Fact::Undecodable);
        assert_eq!(date_fact(None, None, None), Fact::Missing);
        assert!(
            Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(
                DateRange::default()
            ))))
            .validate()
            .is_err()
        );
        struct Typed;
        impl EvaluationView for Typed {}
        impl MetadataView for Typed {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, _: NumberField) -> Fact<u32> {
                Fact::Missing
            }
            fn score(&self) -> Fact<Score> {
                Fact::Value(Score::BothLost)
            }
            fn time_controls(&self) -> Fact<TimeControls> {
                Fact::Value(
                    TimeControls::single(TimeControl::Rapid)
                        .union(TimeControls::single(TimeControl::Blitz)),
                )
            }
        }
        let test = |m| {
            CompiledMetadata::new(&Query::new(Expr::atom(RecordAtom::Metadata(m))), &Caps)
                .unwrap()
                .evaluate(&Typed, &mut String::new())
        };
        assert_eq!(test(MetadataAtom::Score(Score::BothLost)), Ok(Truth::Yes));
        assert_eq!(test(MetadataAtom::Score(Score::Draw)), Ok(Truth::No));
        assert_eq!(
            test(MetadataAtom::TimeControl(TimeControl::Rapid)),
            Ok(Truth::Yes)
        );
        assert_eq!(
            test(MetadataAtom::TimeControl(TimeControl::Blitz)),
            Ok(Truth::Yes)
        );
        assert_eq!(
            test(MetadataAtom::TimeControl(TimeControl::Classical)),
            Ok(Truth::No)
        );
    }
    #[test]
    fn metadata_boolean_missing_and_preflight() {
        let event = text(TextField::Event, "Zürich");
        let site = text(TextField::Site, "Paris");
        let eval = |e: Expr<RecordAtom>, v: &View| {
            CompiledMetadata::new(&Query::new(e), &Caps)
                .unwrap()
                .evaluate(v, &mut String::new())
        };
        let v = View {
            event: Fact::Value("ZURICH"),
            site: Fact::Missing,
            year: Fact::Missing,
        };
        assert_eq!(
            eval(event.clone().and(site.clone()), &v),
            Ok(Truth::Unknown)
        );
        assert_eq!(eval(event.clone().or(site.clone()), &v), Ok(Truth::Yes));
        assert_eq!(eval(site.clone().negate(), &v), Ok(Truth::Unknown));
        assert_eq!(
            eval(event.clone().and(missing(Field::Text(TextField::Site))), &v),
            Ok(Truth::Yes)
        );
        let v = View {
            site: Fact::Value("Zürich"),
            event: Fact::Value("Paris"),
            year: Fact::Missing,
        };
        assert_eq!(eval(event.clone(), &v), Ok(Truth::No));
        assert_eq!(eval(site, &v), Ok(Truth::No));
        let v = View {
            site: Fact::Undecodable,
            ..v
        };
        assert!(matches!(
            eval(missing(Field::Text(TextField::Site)), &v),
            Err(QueryError::Undecodable(_))
        ));
        let hidden = Query::new(Expr::True.or(text(TextField::Round, "1")));
        assert!(matches!(
            CompiledMetadata::new(&hidden, &Caps),
            Err(QueryError::Unsupported(_))
        ));
        let invalid = Query::new(Expr::False.and(text(TextField::Event, " ")));
        assert!(matches!(
            CompiledMetadata::new(&invalid, &Caps),
            Err(QueryError::Invalid(_))
        ));
        let mut deep = Expr::True;
        for _ in 0..33 {
            deep = deep.negate();
        }
        assert_eq!(Query::new(deep).validate(), Err(QueryError::ResourceLimit));
    }
    #[test]
    fn independent_and_simultaneous_position_conditions_differ() {
        // White rook is present on one board, zero white pawns on the other.
        let boards = [
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/P7/R3K3 w - - 0 1").unwrap(),
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
        ];
        let rook = Expr::atom(BoardAtom::RoleCount {
            color: Color::White,
            role: Role::Rook,
            min: 1,
            max: 1,
        });
        let pawnless = Expr::atom(BoardAtom::PawnMask {
            color: Color::White,
            mask: 0,
        });
        let a = CompiledBoard::new(&rook).unwrap();
        let b = CompiledBoard::new(&pawnless).unwrap();
        assert!(boards.iter().any(|x| a.holds(x)) && boards.iter().any(|x| b.holds(x)));
        let together = CompiledBoard::new(&rook.clone().and(pawnless)).unwrap();
        assert!(!boards.iter().any(|x| together.holds(x)));
        let not_rook = CompiledBoard::new(&rook.negate()).unwrap();
        assert!(boards.iter().any(|x| not_rook.holds(x)));
        assert!(boards.iter().any(|x| a.holds(x)));
    }

    #[test]
    fn replay_clauses_independent_simultaneous_negative_and_branch_witnesses() {
        let boards = [
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/P7/R3K3 w - - 0 1").unwrap(),
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap(),
        ];
        let w = Window::new(
            1,
            40,
            1,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let rook = Expr::atom(BoardAtom::RoleCount {
            color: Color::White,
            role: Role::Rook,
            min: 1,
            max: 1,
        });
        let pawnless = Expr::atom(BoardAtom::PawnMask {
            color: Color::White,
            mask: 0,
        });
        let exists = |expression| {
            Expr::atom(RecordAtom::Exists(
                PositionSearch::new(expression, w).unwrap(),
            ))
        };
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        let labels = MoveLabels::new(&boards[0]);
        let mut scratch = String::new();
        let query = Query::new(exists(rook.clone()).and(exists(pawnless.clone())))
            .with_projection(Projection::AllWitnesses);
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        let ep = |ply, next| OccurrenceRef {
            game: GameId(1),
            variation: &[],
            ply,
            next,
        };
        state.observe(&boards[0], labels, ep(0, Some(10))).unwrap();
        let mut prefix = Vec::new();
        state.save_prefix(&mut prefix);
        state.observe(&boards[1], labels, ep(1, None)).unwrap();
        state.restore_prefix(&prefix).unwrap();
        state
            .branch_root(OccurrenceRef {
                game: GameId(1),
                variation: &[0, 0],
                ply: 0,
                next: Some(11),
            })
            .unwrap();
        let (truth, hits) = state.finish(&view, &mut scratch).unwrap();
        assert_eq!(truth, Truth::Yes);
        assert_eq!(
            hits.iter()
                .map(|h| (h.clause, h.ply, h.variation.clone(), h.next))
                .collect::<Vec<_>>(),
            vec![
                (0, 0, vec![], Some(10)),
                (1, 1, vec![], None),
                (0, 0, vec![0, 0], Some(11))
            ]
        );
        assert!(hits.iter().all(|h| h.borrowed().well_formed()));
        for (expression, expected) in [
            (exists(rook.clone().and(pawnless)), Truth::No),
            (exists(rook.clone()).negate(), Truth::No),
            (exists(rook.negate()), Truth::Yes),
        ] {
            let q = Query::new(expression);
            let p = ReplayPlan::new(&q, &Caps).unwrap();
            let mut s = p.state();
            for (i, b) in boards.iter().enumerate() {
                s.observe(b, labels, ep(i as u32, None)).unwrap();
            }
            assert_eq!(s.finish(&view, &mut scratch).unwrap().0, expected);
        }
        assert!(matches!(
            ReplayPlan::new(&query, &MainlineCaps),
            Err(QueryError::Unsupported(_))
        ));
        state.reset();
        assert_eq!(
            state.finish(&view, &mut scratch).unwrap(),
            (Truth::No, &[][..])
        );
        let black = gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 b - - 0 17").unwrap();
        let labels = MoveLabels::new(&black);
        assert_eq!(
            (0..5)
                .map(|p| labels.at(p, MoveNumbering::Fen))
                .collect::<Vec<_>>(),
            vec![17, 17, 18, 18, 19]
        );
        assert_eq!(
            (0..5)
                .map(|p| labels.at(p, MoveNumbering::Relative))
                .collect::<Vec<_>>(),
            vec![1, 1, 2, 2, 3]
        );
    }

    #[test]
    fn exact_identity_and_occurrence_do_not_saturate_at_255() {
        let parse = |fen| gigachess::fen::parse_fen(fen).unwrap();
        let rights = parse("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let no_rights = parse("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1");
        assert!(!ExactPosition::from_board(&rights).holds(&no_rights));
        let target = ExactPosition::from_board(&rights);
        let query = Query::new(Expr::True);
        let snapshot = Snapshot {
            source: [19; 16],
            generation: 7,
        };
        let request = PageRequest::new(1).unwrap();
        let mut collector = ExplorerCollector::new_mode(
            snapshot,
            &query,
            &target,
            &request,
            &Caps,
            ExplorerOutput::Rows,
        )
        .unwrap();
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        // Native traversal has already established the first occurrence.
        // The collector and portable result must not truncate its coordinate.
        collector.push(GameId(19), 513, None, &view).unwrap();
        let result = collector.finish().unwrap();
        assert_eq!(result.rows[0].ply, 513);
        assert_eq!(result.rows[0].next, None);
    }

    #[test]
    fn exact_positions_and_terminal_share_replay() {
        let parse = |fen| gigachess::fen::parse_fen(fen).unwrap();
        let a = parse("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 12");
        let b = parse("4k3/8/8/3pP3/8/8/8/4K3 w - d6 4 19");
        let c = parse("4k3/8/8/3pP3/8/8/8/4K3 w - - 0 12");
        let exact = ExactPosition::from_board(&a);
        assert_eq!(exact, ExactPosition::from_board(&b));
        assert_ne!(exact, ExactPosition::from_board(&c));
        let atom = Expr::atom(BoardAtom::Exact(exact.clone()));
        let compiled = CompiledBoard::new(&atom).unwrap();
        assert!(!compiled.needs_checkers() && compiled.holds(&b) && !compiled.holds(&c));
        // Verify ExactPosition::holds on boards mutated via play_fast (stale checkers),
        // including legal vs pinned-illegal en-passant positions.
        let mut fast_board = parse("k3r3/8/8/8/3p4/8/4P3/4K3 w - - 0 1");
        let e2e4 = fast_board
            .legal_moves()
            .into_iter()
            .find(|m| m.from().index() == 12 && m.to().index() == 28)
            .unwrap();
        let mut ref_board = fast_board;
        fast_board.play_fast(e2e4).unwrap();
        ref_board.play_checkered(e2e4).unwrap();
        assert_eq!(
            ExactPosition::from_board(&fast_board),
            ExactPosition::from_board(&ref_board)
        );
        assert!(ExactPosition::from_board(&ref_board).holds(&fast_board));
        let no_ep = parse("4k3/8/8/3p4/8/8/8/4K3 w - - 0 12");
        let irrelevant = parse("4k3/8/8/3p4/8/8/8/4K3 w - d6 0 12");
        assert_eq!(
            ExactPosition::from_board(&no_ep),
            ExactPosition::from_board(&irrelevant)
        );
        let query = Query::new(Expr::atom(RecordAtom::Terminal(
            chessdb::metadata::Ending::Mate,
        )));
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        assert!(plan.needs_replay() && plan.needs_checkers() && !state.decided());
        let mate = parse("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1");
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        state
            .observe(
                &mate,
                MoveLabels::new(&mate),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: None,
                },
            )
            .unwrap();
        assert!(state.decided());
        assert_eq!(
            state.finish(&view, &mut String::new()).unwrap().0,
            Truth::Yes
        );
        state.reset();
        state
            .observe(
                &no_ep,
                MoveLabels::new(&no_ep),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: None,
                },
            )
            .unwrap();
        assert_eq!(
            state.finish(&view, &mut String::new()).unwrap().0,
            Truth::No
        );
    }
    #[test]
    fn header_decision_preserves_missing_and_decode_errors() {
        let w = Window::new(1, 2, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let ex = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::True, w).unwrap(),
        ));
        let site = text(TextField::Site, "Paris");
        let view = View {
            event: Fact::Missing,
            site: Fact::Value("Rome"),
            year: Fact::Missing,
        };
        let mut scratch = String::new();
        let plan = ReplayPlan::new(&Query::new(site.clone().and(ex.clone())), &Caps).unwrap();
        assert_eq!(plan.header_decision(&view, &mut scratch), Some(false));
        let plan =
            ReplayPlan::new(&Query::new(site.clone().negate().or(ex.clone())), &Caps).unwrap();
        assert_eq!(plan.header_decision(&view, &mut scratch), Some(true));
        let absent = View {
            site: Fact::Missing,
            ..view
        };
        assert_eq!(plan.header_decision(&absent, &mut scratch), None);
        let bad = View {
            site: Fact::Undecodable,
            ..absent
        };
        assert_eq!(plan.header_decision(&bad, &mut scratch), None);
        let labels = MoveLabels::new(&Board::startpos());
        let plan = ReplayPlan::new(&Query::new(ex), &Caps).unwrap();
        let state = plan.state();
        assert!(!state.line_exhausted(labels, 4, false));
        assert!(state.line_exhausted(labels, 5, false));
    }
    #[test]
    fn windows_and_branch_prefix_are_local() {
        let w = Window::new(
            2,
            3,
            2,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let mut state = Persistence::default();
        assert_eq!(state.observe(w, 0, 1, true), None);
        assert_eq!(state.observe(w, 1, 2, true), None);
        let prefix = state;
        assert_eq!(state.observe(w, 2, 2, true), Some(1));
        assert_eq!(state.observe(w, 3, 4, true), None);
        let mut sibling = prefix;
        assert_eq!(sibling.observe(w, 2, 2, false), None);
        assert_eq!(sibling.observe(w, 3, 3, true), None);
        assert_eq!(sibling.observe(w, 4, 3, true), Some(3));
        assert_eq!(sibling.observe(w, 7, 3, true), None);
    }
    #[test]
    fn resume_bound_is_only_for_count_free_id_pages() {
        let q = Query::new(Expr::True);
        let snapshot = Snapshot {
            source: [3; 16],
            generation: 1,
        };
        let request = PageRequest::new(1).unwrap();
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        let mut collector = PageCollector::new(snapshot, &q, &request).unwrap();
        collector.push(GameId(1), &view).unwrap();
        collector.push(GameId(2), &view).unwrap();
        let cursor = collector.finish().unwrap().next.unwrap();
        let request = PageRequest::new(1).unwrap().after(cursor.clone());
        assert_eq!(
            PageCollector::new(snapshot, &q, &request)
                .unwrap()
                .ordered_resume_after(),
            Some(GameId(1))
        );
        let only = PageRequest::count_only();
        assert!(only.wants_total());
        let mut count = PageCollector::new(snapshot, &q, &only).unwrap();
        count.push(GameId(1), &view).unwrap();
        count.push(GameId(2), &view).unwrap();
        let page = count.finish().unwrap();
        assert_eq!(page.exact_total, Some(2));
        assert!(page.ids.is_empty() && page.next.is_none());
        assert!(matches!(
            PageCollector::new(snapshot, &q, &PageRequest::count_only().after(cursor)),
            Err(QueryError::Invalid(_))
        ));
        let counted = request.with_total();
        assert_eq!(
            PageCollector::new(snapshot, &q, &counted)
                .unwrap()
                .ordered_resume_after(),
            None
        );
    }
    #[test]
    fn ordered_pages_missing_last_snapshot_and_query_bound() {
        let q = Query::new(Expr::True).with_sort(Sort::YearDescending);
        let snap = Snapshot {
            source: [1; 16],
            generation: 2,
        };
        let request = PageRequest::new(2).unwrap().with_total();
        let mut p = PageCollector::new(snap, &q, &request).unwrap();
        let rows = [
            (4, Fact::Missing),
            (3, Fact::Value(2025)),
            (2, Fact::Value(2025)),
            (1, Fact::Value(1999)),
        ];
        for (id, year) in rows {
            p.push(
                GameId(id),
                &View {
                    event: Fact::Missing,
                    site: Fact::Missing,
                    year,
                },
            )
            .unwrap();
        }
        let page = p.finish().unwrap();
        assert_eq!(page.ids, vec![GameId(2), GameId(3)]);
        assert_eq!(page.exact_total, Some(4));
        let request = PageRequest::new(3)
            .unwrap()
            .after(page.next.unwrap())
            .with_total();
        assert!(matches!(
            PageCollector::new(
                Snapshot {
                    generation: 3,
                    ..snap
                },
                &q,
                &request
            ),
            Err(QueryError::StaleCursor)
        ));
        assert!(matches!(
            PageCollector::new(snap, &q.clone().with_sort(Sort::Id), &request),
            Err(QueryError::CursorQueryMismatch)
        ));
        let mut p = PageCollector::new(snap, &q, &request).unwrap();
        for (id, year) in rows {
            p.push(
                GameId(id),
                &View {
                    event: Fact::Missing,
                    site: Fact::Missing,
                    year,
                },
            )
            .unwrap();
        }
        assert_eq!(
            p.finish().unwrap(),
            Page {
                ids: vec![GameId(1), GameId(4)],
                next: None,
                exact_total: Some(4)
            }
        );
        assert_eq!(
            Cancellation(Some(&|| true)).check(),
            Err(QueryError::Cancelled)
        );
    }

    #[test]
    fn boolean_replay_exhaustion_and_specialized_kernels_match_full_traversal() {
        // 1. Verify 7-state Boolean short-circuit table against Expr::evaluate
        // across all combinations of constant external outcomes and unsettled board outcomes.
        fn concrete(code: u8, omega: bool) -> Result<Truth> {
            match code {
                0 => Ok(Truth::Yes),
                1 => Ok(Truth::No),
                2 => Ok(Truth::Unknown),
                3 => Err(QueryError::Undecodable("ext")),
                4 => Ok(Truth::known(omega)),
                _ => Ok(Truth::known(!omega)),
            }
        }
        fn abs_state(code: u8) -> u8 {
            match code {
                0 => bstate::YES,
                1 => bstate::NO,
                2 | 3 => bstate::EXT_CONST,
                _ => bstate::PEND_PURE,
            }
        }
        fn check_invariant(state: u8, r0: &Result<Truth>, r1: &Result<Truth>) {
            match state {
                bstate::YES => {
                    assert_eq!(r0, &Ok(Truth::Yes));
                    assert_eq!(r1, &Ok(Truth::Yes));
                }
                bstate::NO => {
                    assert_eq!(r0, &Ok(Truth::No));
                    assert_eq!(r1, &Ok(Truth::No));
                }
                bstate::YES_ERR => {
                    assert_eq!(r0, r1);
                    assert!(matches!(r0, Ok(Truth::Yes) | Err(_)));
                }
                bstate::NO_ERR => {
                    assert_eq!(r0, r1);
                    assert!(matches!(r0, Ok(Truth::No) | Err(_)));
                }
                bstate::EXT_CONST => {
                    assert_eq!(r0, r1);
                }
                bstate::PEND_PURE => {
                    assert!(matches!(r0, Ok(Truth::Yes | Truth::No)));
                    assert!(matches!(r1, Ok(Truth::Yes | Truth::No)));
                }
                bstate::UNSETTLED => {}
                _ => unreachable!(),
            }
        }
        for a in 0..6u8 {
            let sa = abs_state(a);
            check_invariant(
                bstate::NOT[sa as usize],
                &concrete(a, false).map(Truth::negate),
                &concrete(a, true).map(Truth::negate),
            );
            for b in 0..6u8 {
                let sb = abs_state(b);
                for c in 0..6u8 {
                    let sc = abs_state(c);
                    // (a AND b) AND c, (a OR b) AND c, NOT(a AND b) OR c
                    let shapes: [(u8, Expr<u8>); 3] = [
                        (
                            bstate::AND[bstate::AND[sa as usize][sb as usize] as usize]
                                [sc as usize],
                            Expr::All(vec![Expr::atom(a), Expr::atom(b), Expr::atom(c)]),
                        ),
                        (
                            bstate::AND[bstate::or(sa, sb) as usize][sc as usize],
                            Expr::All(vec![
                                Expr::Any(vec![Expr::atom(a), Expr::atom(b)]),
                                Expr::atom(c),
                            ]),
                        ),
                        (
                            bstate::or(
                                bstate::NOT[bstate::AND[sa as usize][sb as usize] as usize],
                                sc,
                            ),
                            Expr::Any(vec![
                                Expr::All(vec![Expr::atom(a), Expr::atom(b)]).negate(),
                                Expr::atom(c),
                            ]),
                        ),
                    ];
                    for (st, expr) in shapes {
                        let r0 = expr.evaluate(&mut |&leaf| concrete(leaf, false));
                        let r1 = expr.evaluate(&mut |&leaf| concrete(leaf, true));
                        check_invariant(st, &r0, &r1);
                    }
                }
            }
        }

        // 2. End-to-end replay test comparing early termination + specialized kernels
        // against exhaustive ply-by-ply ReplayState traversal.
        let mut line = Vec::new();
        let mut b = Board::startpos();
        line.push((b, None));
        // Play 1. e4 e5 2. Nf3 Nc6 3. Bc4 Bc5 4. d3 Nf6 5. O-O O-O
        for (from, to) in [
            (12u8, 28u8),
            (52, 36),
            (6, 21),
            (57, 42),
            (5, 26),
            (61, 34),
            (11, 19),
            (62, 45),
            (4, 7),
            (60, 63),
        ] {
            let mv = b
                .legal_moves()
                .into_iter()
                .find(|m| m.from().index() as u8 == from && m.to().index() as u8 == to)
                .unwrap();
            line.last_mut().unwrap().1 = Some(mv.word());
            b.play_checkered(mv).unwrap();
            line.push((b, None));
        }

        let w_early =
            Window::new(1, 2, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let w_full =
            Window::new(1, 10, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let mut frag_bc4 = chessdb::Fragment::default();
        frag_bc4
            .men
            .push((26, chessdb::Man::Piece(Color::White, Role::Bishop)));
        let frag_cond = FragmentCondition::new(frag_bc4);
        let mat_3queens = MaterialCondition {
            white: SideMaterial {
                pawns: Some(Count::exactly(9)),
                ..Default::default()
            },
            ..Default::default()
        };
        let mat_1queen = MaterialCondition {
            white: SideMaterial {
                queens: Some(Count::exactly(1)),
                ..Default::default()
            },
            ..Default::default()
        };

        let ex_frag_early = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::atom(BoardAtom::Fragment(frag_cond.clone())), w_early)
                .unwrap(),
        ));
        let ex_frag_full = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::atom(BoardAtom::Fragment(frag_cond)), w_full).unwrap(),
        ));
        let ex_mat_impossible = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::atom(BoardAtom::Material(mat_3queens)), w_full).unwrap(),
        ));
        let ex_mat_1q = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::atom(BoardAtom::Material(mat_1queen)), w_full).unwrap(),
        ));
        let ex_exact_after_bc4 = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(BoardAtom::Exact(ExactPosition::from_board(&line[5].0))),
                w_full,
            )
            .unwrap(),
        ));

        let view_ok = View {
            event: Fact::Value("Zürich"),
            site: Fact::Missing,
            year: Fact::Value(2025),
        };
        let view_bad = View {
            event: Fact::Undecodable,
            site: Fact::Missing,
            year: Fact::Value(2025),
        };

        for (expr, expect_early_stop, view) in [
            // Conjunction where first clause expires at move 2 before Bc4 on move 3: stops at ply 4!
            (ex_frag_early.clone().and(ex_mat_1q.clone()), true, &view_ok),
            // Conjunction where material is hopeless at ply 0: stops immediately at ply 0!
            (
                ex_frag_full.clone().and(ex_mat_impossible.clone()),
                true,
                &view_ok,
            ),
            // Conjunction where both match by ply 5: stops at ply 5!
            (ex_frag_full.clone().and(ex_mat_1q.clone()), true, &view_ok),
            // Disjunction where first clause matches at ply 0: stops at ply 0 under Projection::Ids!
            (ex_mat_1q.clone().or(ex_frag_full.clone()), true, &view_ok),
            // Single fragment & single exact kernels:
            (ex_frag_full.clone(), true, &view_ok),
            (ex_exact_after_bc4.clone(), true, &view_ok),
            // Metadata prefix + combined fragment & material:
            (
                Expr::All(vec![
                    text(TextField::Event, "Zürich"),
                    ex_frag_early.clone(),
                    ex_mat_1q.clone(),
                ]),
                true,
                &view_ok,
            ),
            // Undecodable metadata before impossible board clause still returns Err(Undecodable)!
            (
                Expr::All(vec![
                    text(TextField::Event, "Zürich"),
                    ex_mat_impossible.clone(),
                ]),
                true,
                &view_bad,
            ),
        ] {
            for projection in [
                Projection::Ids,
                Projection::FirstWitnessPerClause,
                Projection::AllWitnesses,
            ] {
                let query = Query::new(expr.clone()).with_projection(projection);
                let plan = ReplayPlan::new(&query, &Caps).unwrap();
                let labels = MoveLabels::new(&line[0].0);

                // Exhaustive baseline
                let mut full_state = plan.state();
                for (ply, (board, next)) in line.iter().enumerate() {
                    full_state
                        .observe(
                            board,
                            labels,
                            OccurrenceRef {
                                game: GameId(7),
                                variation: &[],
                                ply: ply as u32,
                                next: *next,
                            },
                        )
                        .unwrap();
                }
                let full_res = full_state
                    .finish(view, &mut String::new())
                    .map(|(t, w)| (t, w.to_vec()));

                // Early-terminated ReplayState
                let mut fast_state = plan.state();
                let mut visited = 0usize;
                for (ply, (board, next)) in line.iter().enumerate() {
                    visited += 1;
                    fast_state
                        .observe_native(
                            board,
                            labels,
                            OccurrenceRef {
                                game: GameId(7),
                                variation: &[],
                                ply: ply as u32,
                                next: *next,
                            },
                        )
                        .unwrap();
                    if fast_state.decided() || fast_state.line_exhausted(labels, ply as u32, false)
                    {
                        break;
                    }
                }
                if projection == Projection::Ids && expect_early_stop {
                    assert!(visited < line.len(), "expected early stop for {expr:?}");
                }
                let fast_res = fast_state
                    .finish(view, &mut String::new())
                    .map(|(t, w)| (t, w.to_vec()));
                assert_eq!(fast_res, full_res);

                let mut fused = plan.state();
                for (ply, (board, next)) in line.iter().enumerate() {
                    if fused
                        .observe_native_and_stop(
                            board,
                            labels,
                            OccurrenceRef {
                                game: GameId(7),
                                variation: &[],
                                ply: ply as u32,
                                next: *next,
                            },
                        )
                        .unwrap()
                    {
                        break;
                    }
                }
                assert_eq!(
                    fused
                        .finish(view, &mut String::new())
                        .map(|(t, w)| (t, w.to_vec())),
                    full_res
                );
                if projection == Projection::Ids {
                    let mut direct = plan.state();
                    for (ply, (board, next)) in line.iter().enumerate() {
                        if direct
                            .observe_mainline_id_board_and_stop(
                                board,
                                labels,
                                GameId(7),
                                ply as u32,
                            )
                            .unwrap()
                        {
                            break;
                        }
                        if let Some(word) = *next {
                            direct.advance_move(board, word);
                        }
                    }
                    assert_eq!(
                        direct
                            .finish(view, &mut String::new())
                            .map(|(t, w)| (t, w.to_vec())),
                        full_res
                    );
                }

                // Specialized kernel check (when applicable)
                if projection == Projection::Ids
                    && let Ok(Truth::Yes) = plan.evaluate_metadata_prefix(view, &mut String::new())
                    && let Some(kernel) = plan.residual_mainline_kernel()
                {
                    let mut kstate = kernel.state(&line[0].0);
                    let mut kvisited = 0usize;
                    for (ply, (board, next)) in line.iter().enumerate() {
                        kvisited += 1;
                        kstate.observe_board(board, ply as u32);
                        if kstate.done() {
                            break;
                        }
                        if let Some(word) = *next {
                            kstate.advance_move(board, word);
                        }
                    }
                    assert!(kvisited < line.len());
                    assert_eq!(Ok((Truth::known(kstate.found()), vec![])), full_res);
                }
            }
        }
    }

    #[test]
    fn active_lane_stop_matches_legacy_clause_walk() {
        use chessdb::metadata::Ending;
        let board = Board::startpos();
        let labels = MoveLabels::new(&board);
        let clause = |last, scope| {
            Expr::atom(RecordAtom::Exists(
                PositionSearch::new(
                    exact_atom(&board),
                    Window::new(1, last, 1, MoveNumbering::Relative, scope).unwrap(),
                )
                .unwrap(),
            ))
        };
        let a = clause(2, VariationScope::Mainline);
        let b = clause(4, VariationScope::AllVariations);
        let c = clause(6, VariationScope::AllVariations);
        let shapes = [
            a.clone().and(b.clone()).or(c.clone().negate()),
            a.clone().or(b.clone().negate().and(c.clone())),
            Expr::All(vec![
                text(TextField::Event, "X"),
                a.clone(),
                b.clone().or(c.clone().negate()),
            ]),
            Expr::All(vec![
                a.clone(),
                b.clone(),
                c.clone(),
                Expr::atom(RecordAtom::Terminal(Ending::Other)),
            ]),
        ];
        for expr in shapes {
            for projection in [
                Projection::Ids,
                Projection::FirstWitnessPerClause,
                Projection::AllWitnesses,
            ] {
                let query = Query::new(expr.clone()).with_projection(projection);
                let plan = ReplayPlan::new(&query, &Caps).unwrap();
                for found in 0u64..8 {
                    for impossible in 0u64..8 {
                        for ending in [None, Some(Ending::Other)] {
                            let mut state = plan.state();
                            state.found = found;
                            state.impossible = impossible;
                            state.ending = ending;
                            let seen = |i: usize| found & (1 << i) != 0;
                            let excluded = |i: usize| impossible & (1 << i) != 0;
                            let settled = |i: usize| {
                                let c = &plan.clauses[i];
                                let more = c.positive
                                    && (projection == Projection::AllWitnesses
                                        || (projection == Projection::FirstWitnessPerClause
                                            && c.window.scope() == VariationScope::AllVariations));
                                excluded(i) || (seen(i) && !more)
                            };
                            let root_stop =
                                |root, expired: &dyn Fn(usize) -> bool| match root {
                                    bstate::NO | bstate::NO_ERR => true,
                                    bstate::YES | bstate::YES_ERR | bstate::EXT_CONST => {
                                        projection == Projection::Ids
                                            || plan.clauses.iter().enumerate().all(|(i, c)| {
                                                !c.positive || settled(i) || expired(i)
                                            })
                                    }
                                    _ => false,
                                };
                            let root = plan.eval_bool_program(ending, |i| {
                                if seen(i) {
                                    bstate::YES
                                } else if excluded(i) {
                                    bstate::NO
                                } else {
                                    bstate::PEND_PURE
                                }
                            });
                            let decided = !(plan.terminal && ending.is_none())
                                && (root_stop(root, &|_| false)
                                    || (0..plan.clauses.len()).all(settled));
                            assert_eq!(state.decided(), decided);
                            for ply in 0..16 {
                                let expired = |i: usize| {
                                    labels.at(ply, plan.clauses[i].window.numbering())
                                        > u32::from(plan.clauses[i].window.last())
                                };
                                for variation in [false, true] {
                                    let line = if !variation && plan.terminal && ending.is_none() {
                                        false
                                    } else {
                                        let root = plan.eval_bool_program(ending, |i| {
                                            if seen(i) {
                                                bstate::YES
                                            } else if excluded(i) || expired(i) {
                                                bstate::NO
                                            } else {
                                                bstate::PEND_PURE
                                            }
                                        });
                                        (if variation {
                                            decided
                                        } else {
                                            root_stop(root, &expired)
                                        }) || plan.clauses.iter().enumerate().all(|(i, c)| {
                                            (variation
                                                && c.window.scope() == VariationScope::Mainline)
                                                || settled(i)
                                                || expired(i)
                                        })
                                    };
                                    assert_eq!(state.line_exhausted(labels, ply, variation), line);
                                    assert_eq!(
                                        state.stop_after_observe(labels, ply, variation),
                                        decided || line
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        let query = Query::new(Expr::All(vec![a; 64]));
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        assert_eq!(state.active_mask(), u64::MAX);
        state.exclude_material(1 << 63);
        assert_eq!(state.active_mask(), u64::MAX >> 1);
        assert!(state.decided());
    }

    #[test]
    fn prepared_opening_rows_enforces_limits_and_matches_collector() {
        use chessdb::read::{OpeningPreparationLimits, PreparedOpening};
        let snap = Snapshot {
            source: [9; 16],
            generation: 4,
        };
        let target = ExactPosition::from_board(&Board::startpos());
        let q_id = Query::new(Expr::True);
        assert_eq!(
            PreparedOpeningRowsBuilder::new(
                snap,
                &q_id,
                &target,
                OpeningPreparationLimits::new(0, 0, 10)
            )
            .err(),
            Some(QueryError::ResourceLimit)
        );
        let mut too_many = PreparedOpeningRowsBuilder::new(
            snap,
            &q_id,
            &target,
            OpeningPreparationLimits::new(4096, 8192, 1),
        )
        .unwrap();
        too_many
            .push(ExplorerRow {
                id: GameId(1),
                ply: 0,
                next: Some(12),
            })
            .unwrap();
        assert_eq!(
            too_many.push(ExplorerRow {
                id: GameId(2),
                ply: 0,
                next: None,
            }),
            Err(QueryError::ResourceLimit)
        );

        let (mut builder, _) = PreparedOpeningRowsBuilder::with_metadata(
            snap,
            &Query::new(Expr::True).with_sort(Sort::YearDescending),
            &target,
            OpeningPreparationLimits::default(),
            &Caps,
        )
        .unwrap();
        for (id, next) in [(1, Some(12)), (5, Some(12)), (9, None)] {
            builder
                .push(ExplorerRow {
                    id: GameId(id),
                    ply: 0,
                    next,
                })
                .unwrap();
        }
        let prepared = builder.finish();
        assert_eq!(prepared.selection().sort(), Sort::Id);
        assert!(prepared.retained_bytes() >= 3 * std::mem::size_of::<ExplorerRow>());
        assert_eq!(prepared.count(snap, Cancellation::default()), Ok(3));
        assert_eq!(
            prepared.count(
                Snapshot {
                    generation: 5,
                    ..snap
                },
                Cancellation::default()
            ),
            Err(QueryError::StaleCursor)
        );
        let p1 = prepared
            .rows(
                snap,
                &q_id,
                &target,
                &PageRequest::new(2).unwrap(),
                &Caps,
                Cancellation::default(),
                |id, _| Ok(SortKey::by_id(id)),
            )
            .unwrap();
        assert_eq!(p1.page.ids, vec![GameId(1), GameId(5)]);
        let p2 = prepared
            .rows(
                snap,
                &q_id,
                &target,
                &PageRequest::new(2).unwrap().after(p1.page.next.unwrap()),
                &Caps,
                Cancellation::default(),
                |id, _| Ok(SortKey::by_id(id)),
            )
            .unwrap();
        assert_eq!(p2.page.ids, vec![GameId(9)]);
        assert!(p2.page.next.is_none());
    }
}
