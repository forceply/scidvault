//! Experimental typed native query contracts. No database layout or replay
//! engine here. Query construction and execution share one typed model.
use crate::matcher;
pub use crate::material::{Count, MaterialCondition, PawnFlags, SideMaterial};
pub use crate::metadata::{DateRange, EcoCode, EcoRange, PartialDate, Range, TimeControl};
use crate::text::{Needle, TextMatch};
use crate::{Fragment, GameId, MoveNumbering, OccurrenceRef};
pub use crate::{annotation, events};
use gigachess::{Board, Color, Role, Square, Variant};
use std::collections::BTreeMap;

#[path = "query_cursor.rs"]
mod cursor_codec;
pub use cursor_codec::CURSOR_WIRE_MAX_BYTES;
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QueryError {
    Invalid(&'static str),
    Unsupported(&'static str),
    Undecodable(&'static str),
    Cancelled,
    StaleCursor,
    CursorQueryMismatch,
    SnapshotConflict,
    ResourceLimit,
    Backend(&'static str),
}
impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for QueryError {}
pub type Result<T> = std::result::Result<T, QueryError>;

/// Strong Kleene logic: missing data does not turn into a positive match
/// under negation. Only Yes selects a record. Explicit Missing tests absence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    No,
    Yes,
    Unknown,
}
impl Truth {
    pub fn known(b: bool) -> Self {
        if b { Self::Yes } else { Self::No }
    }
    pub fn negate(self) -> Self {
        match self {
            Self::No => Self::Yes,
            Self::Yes => Self::No,
            Self::Unknown => Self::Unknown,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expr<A> {
    True,
    False,
    Atom(A),
    All(Vec<Self>),
    Any(Vec<Self>),
    Not(Box<Self>),
}
impl<A> Expr<A> {
    pub fn atom(a: A) -> Self {
        Self::Atom(a)
    }
    pub fn and(self, other: Self) -> Self {
        Self::All(vec![self, other])
    }
    pub fn or(self, other: Self) -> Self {
        Self::Any(vec![self, other])
    }
    pub fn negate(self) -> Self {
        Self::Not(Box::new(self))
    }
    /// Validate every leaf, even those hidden by Boolean short-circuiting.
    /// Bound depth and total nodes before recursive compilation/evaluation.
    pub fn validate(&self, mut leaf: impl FnMut(&A) -> Result<()>) -> Result<()> {
        fn walk<A>(
            x: &Expr<A>,
            depth: usize,
            n: &mut usize,
            leaf: &mut impl FnMut(&A) -> Result<()>,
        ) -> Result<()> {
            *n += 1;
            if depth > 32 || *n > 4096 {
                return Err(QueryError::ResourceLimit);
            }
            match x {
                Expr::Atom(a) => leaf(a),
                Expr::All(v) | Expr::Any(v) => {
                    if v.is_empty() {
                        return Err(QueryError::Invalid("empty Boolean group"));
                    }
                    for child in v {
                        walk(child, depth + 1, n, leaf)?;
                    }
                    Ok(())
                }
                Expr::Not(a) => walk(a, depth + 1, n, leaf),
                _ => Ok(()),
            }
        }
        walk(self, 0, &mut 0, &mut leaf)
    }
    pub fn compile<B>(&self, f: &mut impl FnMut(&A) -> Result<B>) -> Result<Expr<B>> {
        Ok(match self {
            Self::True => Expr::True,
            Self::False => Expr::False,
            Self::Atom(a) => Expr::Atom(f(a)?),
            Self::All(v) => Expr::All(v.iter().map(|a| a.compile(f)).collect::<Result<_>>()?),
            Self::Any(v) => Expr::Any(v.iter().map(|a| a.compile(f)).collect::<Result<_>>()?),
            Self::Not(a) => Expr::Not(Box::new(a.compile(f)?)),
        })
    }
    pub fn evaluate(&self, f: &mut impl FnMut(&A) -> Result<Truth>) -> Result<Truth> {
        Ok(match self {
            Self::True => Truth::Yes,
            Self::False => Truth::No,
            Self::Atom(a) => f(a)?,
            Self::Not(a) => a.evaluate(f)?.negate(),
            Self::All(v) => {
                let mut unknown = false;
                for a in v {
                    match a.evaluate(f)? {
                        Truth::No => return Ok(Truth::No),
                        Truth::Unknown => unknown = true,
                        Truth::Yes => {}
                    }
                }
                if unknown { Truth::Unknown } else { Truth::Yes }
            }
            Self::Any(v) => {
                let mut unknown = false;
                for a in v {
                    match a.evaluate(f)? {
                        Truth::Yes => return Ok(Truth::Yes),
                        Truth::Unknown => unknown = true,
                        Truth::No => {}
                    }
                }
                if unknown { Truth::Unknown } else { Truth::No }
            }
        })
    }
}

pub use crate::metadata::{AwardMethod, Score, TimeControls};
/// Missing, native undecodable, and backend unsupported are not equivalent.
/// A backend must preflight unsupported fields; a decode error is reported
/// when a needed field is read, never converted to Missing or false.
pub use crate::metadata::{
    CountUnit, EcoExtension, EcoScheme, Fact, Field, MetadataView, NumberField, PlayerSide,
    RatingCategory, RatingKind, RatingSystem, ReportedCount, TextField,
};
/// A relation of the two known ratings. Mean comparisons are exact,
/// including half points, without rounding or integer division.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RatingRelation {
    Mean,
    WhiteMinusBlack,
    AbsoluteDifference,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MetadataAtom {
    Text {
        field: TextField,
        mode: TextMatch,
        value: String,
    },
    Number {
        field: NumberField,
        min: Option<u32>,
        max: Option<u32>,
    },
    Date(DateRange),
    EventDate(DateRange),
    Rating {
        side: PlayerSide,
        kind: RatingKind,
        min: Option<u32>,
        max: Option<u32>,
    },
    ReportedCount {
        unit: CountUnit,
        min: Option<u32>,
        max: Option<u32>,
    },
    RatingPair {
        relation: RatingRelation,
        range: Range,
    },
    EcoRange(EcoRange),
    Score(Score),
    AwardMethod(AwardMethod),
    TimeControl(TimeControl),
    Missing(Field),
    Present(Field),
}
impl MetadataAtom {
    /// All required source facts, without allocation. Pair predicates
    /// require both ratings even if a Boolean branch cannot be reached.
    pub fn fields(&self) -> impl Iterator<Item = Field> {
        let single = |f| [Some(f), None];
        match self {
            Self::Text { field, .. } => single(Field::Text(*field)),
            Self::Number { field, .. } => single(Field::Number(*field)),
            Self::Date(_) => single(Field::Date),
            Self::EventDate(_) => single(Field::EventDate),
            Self::Rating { side, kind, .. } => single(Field::Rating(*side, *kind)),
            Self::ReportedCount { unit, .. } => single(Field::ReportedCount(*unit)),
            Self::RatingPair { .. } => [
                Some(Field::Rating(PlayerSide::White, RatingKind::ELO)),
                Some(Field::Rating(PlayerSide::Black, RatingKind::ELO)),
            ],
            Self::EcoRange(_) => single(Field::EcoCode),
            Self::Score(_) => single(Field::Score),
            Self::AwardMethod(_) => single(Field::AwardMethod),
            Self::TimeControl(_) => single(Field::TimeControl),
            Self::Missing(f) | Self::Present(f) => single(*f),
        }
        .into_iter()
        .flatten()
    }
    fn validate(&self) -> Result<()> {
        match self {
            Self::Text { mode, value, .. }
                if value.len() > 16384 || Needle::new(value, *mode).is_none() =>
            {
                Err(QueryError::Invalid("blank or oversized text predicate"))
            }
            Self::Number { min, max, .. }
            | Self::Rating { min, max, .. }
            | Self::ReportedCount { min, max, .. }
                if min.is_none() && max.is_none() || min.zip(*max).is_some_and(|(a, b)| a > b) =>
            {
                Err(QueryError::Invalid("invalid numeric bounds"))
            }
            Self::RatingPair { relation, range }
                if (range.from.is_none() && range.to.is_none())
                    || range.from.zip(range.to).is_some_and(|(a, b)| a > b)
                    || (*relation != RatingRelation::WhiteMinusBlack
                        && [range.from, range.to].into_iter().flatten().any(|v| v < 0)) =>
            {
                Err(QueryError::Invalid("rating relation bounds"))
            }
            Self::EcoRange(r)
                if !eco_valid(r.from)
                    || !eco_valid(r.to)
                    || eco_scheme(*r).is_err()
                    || eco_bounds(*r).0 > eco_bounds(*r).1 =>
            {
                Err(QueryError::Invalid("ECO range"))
            }
            Self::Date(r) | Self::EventDate(r) => {
                crate::metadata::CompiledDateRange::new(*r).map(|_| ())
            }
            _ => Ok(()),
        }
    }
}
pub use crate::metadata::date_fact;
pub fn eco_valid(c: EcoCode) -> bool {
    c.code <= 499 && c.extension.is_none_or(EcoExtension::valid)
}
fn eco_scheme(r: EcoRange) -> Result<Option<EcoScheme>> {
    let a = r.from.extension.map(|e| e.scheme);
    let b = r.to.extension.map(|e| e.scheme);
    if a.zip(b).is_some_and(|(a, b)| a != b) {
        return Err(QueryError::Invalid("mixed ECO schemes"));
    }
    Ok(a.or(b))
}
fn eco_bounds(r: EcoRange) -> (u32, u32) {
    // 256 leaves per base code, independent of native wire encoding.
    let key = |c: EcoCode, upper: bool| {
        u32::from(c.code) * 256
            + c.extension.map_or(if upper { 255 } else { 0 }, |e| {
                u32::from(e.subdivision) + 1
            })
    };
    (key(r.from, false), key(r.to, true))
}
pub fn eco_matches(code: EcoCode, range: EcoRange) -> Result<Truth> {
    if !eco_valid(code) {
        return Err(QueryError::Undecodable("ECO"));
    }
    let (from, to) = eco_bounds(range);
    let base = u32::from(code.code) * 256;
    if base + 255 < from || base > to {
        return Ok(Truth::No);
    }
    if base >= from && base + 255 <= to {
        return Ok(Truth::Yes);
    }
    let Some(e) = code.extension else {
        return Ok(Truth::Unknown);
    };
    if eco_scheme(range)? != Some(e.scheme) {
        return Ok(Truth::Unknown);
    }
    let key = base + u32::from(e.subdivision) + 1;
    Ok(Truth::known(from <= key && key <= to))
}
pub fn rating_pair(
    view: &impl MetadataView,
    relation: RatingRelation,
    range: Range,
) -> Result<Truth> {
    fn read(r: Fact<u32>) -> Result<Option<i64>> {
        match r {
            Fact::Value(v) if v > 0 => Ok(Some(i64::from(v))),
            Fact::Missing | Fact::Value(_) => Ok(None),
            Fact::Undecodable => Err(QueryError::Undecodable("rating")),
            Fact::Unsupported => Err(QueryError::Unsupported("rating")),
        }
    }
    let w = read(view.rating(PlayerSide::White, RatingKind::ELO))?;
    let b = read(view.rating(PlayerSide::Black, RatingKind::ELO))?;
    let (Some(w), Some(b)) = (w, b) else {
        return Ok(Truth::Unknown);
    };
    let (value, scale) = match relation {
        RatingRelation::Mean => (w + b, 2),
        RatingRelation::WhiteMinusBlack => (w - b, 1),
        RatingRelation::AbsoluteDifference => ((w - b).abs(), 1),
    };
    Ok(Truth::known(
        range.from.is_none_or(|n| value >= i64::from(n) * scale)
            && range.to.is_none_or(|n| value <= i64::from(n) * scale),
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RecordKind {
    Game,
    Analysis,
    GuidingText,
    // Preserve native serialized record discriminants.
    NonPlayable,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Eligibility {
    #[default]
    Games,
    Analysis,
    GamesAndAnalysis,
    GuidingTexts,
}
impl Eligibility {
    pub fn accepts(self, kind: RecordKind) -> bool {
        matches!(
            (self, kind),
            (Self::Games | Self::GamesAndAnalysis, RecordKind::Game)
                | (
                    Self::Analysis | Self::GamesAndAnalysis,
                    RecordKind::Analysis
                )
                | (Self::GuidingTexts, RecordKind::GuidingText)
        )
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FragmentCondition {
    pub look_for: Fragment,
    pub alternatives: Fragment,
    pub exclude: Fragment,
    pub mirror_horizontal: bool,
    pub mirror_vertical: bool,
}
impl FragmentCondition {
    pub fn new(look_for: Fragment) -> Self {
        Self {
            look_for,
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<()> {
        let boards = [&self.look_for, &self.alternatives, &self.exclude];
        if boards.iter().all(|b| b.is_empty()) {
            return Err(QueryError::Invalid("empty fragment"));
        }
        if boards.iter().any(|b| b.men.iter().any(|&(sq, _)| sq > 63)) {
            return Err(QueryError::Invalid("fragment square outside board"));
        }
        let mut seen = 0u64;
        for &(sq, _) in &self.look_for.men {
            let bit = 1u64 << sq;
            if seen & bit != 0 {
                return Err(QueryError::Invalid("multiple required men on one square"));
            }
            seen |= bit;
        }
        Ok(())
    }
}
/// Only existing, qualified pure role-count/exact-pawn primitives here.
/// Exact chess-position identity, independent of halfmove/fullmove
/// clocks, hashing and Board96 transport bytes. Active castling rights
/// retain their rook squares (including Chess960). En passant is part of
/// identity only if a legal pawn capture is available, matching the
/// existing native PlyByte exact-key contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactPosition {
    pieces: [u64; 12],
    black: bool,
    chess960: bool,
    rights: u8,
    rooks: [u8; 4],
    ep: u8,
}
impl ExactPosition {
    /// The caller supplies a valid GigaChess board with live check caches.
    pub fn from_board(b: &Board) -> Self {
        let mut pieces = [0; 12];
        for (c, color) in [Color::White, Color::Black].into_iter().enumerate() {
            for (r, role) in [
                Role::Pawn,
                Role::Knight,
                Role::Bishop,
                Role::Rook,
                Role::Queen,
                Role::King,
            ]
            .into_iter()
            .enumerate()
            {
                pieces[c * 6 + r] = b.piece_bb(color, role);
            }
        }
        let rights = b.castling_rights();
        let mut rooks = [64; 4];
        for (i, rook) in rooks.iter_mut().enumerate() {
            if rights & (1 << i) != 0 {
                *rook = b.castling_rook_square(i as u8).index() as u8;
            }
        }
        Self {
            pieces,
            black: b.turn() == Color::Black,
            chess960: b.is_chess960(),
            rights,
            rooks,
            ep: Self::legal_ep(b),
        }
    }
    /// Canonical bitboard of all pieces of this color and role, using
    /// GigaChess square numbering. Borrows the existing exact identity;
    /// does not reconstruct a board or serialize the key.
    ///
    /// The ordering of the private bitboard array and serialized key
    /// is not part of this accessor's contract.
    #[inline]
    pub const fn piece_bb(&self, color: Color, role: Role) -> u64 {
        let offset = match color {
            Color::White => 0,
            Color::Black => 6,
        };
        self.pieces[offset + role.index()]
    }

    /// Side to move, without interpreting serialized key offsets.
    #[inline]
    pub const fn turn(&self) -> Color {
        if self.black {
            Color::Black
        } else {
            Color::White
        }
    }

    /// Explicit ruleset identity (independent of remaining castling rights).
    #[inline]
    pub const fn variant(&self) -> Variant {
        if self.chess960 {
            Variant::Chess960
        } else {
            Variant::Standard
        }
    }

    /// Legal en-passant target in this exact repetition identity.
    #[inline]
    pub const fn en_passant(&self) -> Option<Square> {
        Square::try_new(self.ep)
    }

    /// Active castling rook, if present. Inactive and out-of-range indices
    /// return None. The index follows GigaChess's castling-right bit order.
    #[inline]
    pub const fn castling_rook(&self, right: u8) -> Option<Square> {
        if right < 4 && self.rights & (1 << right) != 0 {
            Square::try_new(self.rooks[right as usize])
        } else {
            None
        }
    }

    /// GigaChess castling-right mask.
    #[inline]
    pub const fn castling_rights(&self) -> u8 {
        self.rights
    }

    fn legal_ep(b: &Board) -> u8 {
        b.legal_en_passant().map_or(64, |s| s.index() as u8)
    }

    /// Reversible exact identity, no hash collision and no heap allocation.
    /// Layout matches the existing logical 104-byte native exact key;
    /// this is not a new storage-format promise.
    pub fn key(&self) -> [u8; 104] {
        let mut key = [0; 104];
        for (i, p) in self.pieces.iter().enumerate() {
            key[i * 8..i * 8 + 8].copy_from_slice(&p.to_le_bytes());
        }
        key[96..100].copy_from_slice(&[
            u8::from(self.black),
            u8::from(self.chess960),
            self.rights,
            self.ep,
        ]);
        key[100..104].copy_from_slice(&self.rooks);
        key
    }
    /// Compare exact identity on a board. Does not read cached checkers or hash.
    #[inline]
    pub fn holds(&self, b: &Board) -> bool {
        if self.black != (b.turn() == Color::Black)
            || self.pieces[0] != b.piece_bb(Color::White, Role::Pawn)
            || self.pieces[6] != b.piece_bb(Color::Black, Role::Pawn)
            || self.rights != b.castling_rights()
            || self.chess960 != b.is_chess960()
        {
            return false;
        }
        if self.pieces[1] != b.piece_bb(Color::White, Role::Knight)
            || self.pieces[2] != b.piece_bb(Color::White, Role::Bishop)
            || self.pieces[3] != b.piece_bb(Color::White, Role::Rook)
            || self.pieces[4] != b.piece_bb(Color::White, Role::Queen)
            || self.pieces[5] != b.piece_bb(Color::White, Role::King)
            || self.pieces[7] != b.piece_bb(Color::Black, Role::Knight)
            || self.pieces[8] != b.piece_bb(Color::Black, Role::Bishop)
            || self.pieces[9] != b.piece_bb(Color::Black, Role::Rook)
            || self.pieces[10] != b.piece_bb(Color::Black, Role::Queen)
            || self.pieces[11] != b.piece_bb(Color::Black, Role::King)
        {
            return false;
        }
        if self.rights != 0 {
            for (i, &rook) in self.rooks.iter().enumerate() {
                if self.rights & (1 << i) != 0
                    && rook != b.castling_rook_square(i as u8).index() as u8
                {
                    return false;
                }
            }
        }
        if self.ep == 64 && b.en_passant().is_none() {
            return true;
        }
        self.ep == Self::legal_ep(b)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardAtom {
    Exact(ExactPosition),
    Material(MaterialCondition),
    Fragment(FragmentCondition),
    RoleCount {
        color: Color,
        role: Role,
        min: u8,
        max: u8,
    },
    PawnMask {
        color: Color,
        mask: u64,
    },
}
impl BoardAtom {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Fragment(f) => f.validate(),
            Self::Material(m) => m.validate(),
            Self::RoleCount { min, max, .. } if min > max || *max > 64 => {
                Err(QueryError::Invalid("role count bounds"))
            }
            _ => Ok(()),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VariationScope {
    Mainline,
    AllVariations,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    first: u16,
    last: u16,
    length: u16,
    numbering: MoveNumbering,
    scope: VariationScope,
}
impl Window {
    pub fn new(
        first: u16,
        last: u16,
        length: u16,
        numbering: MoveNumbering,
        scope: VariationScope,
    ) -> Result<Self> {
        if first == 0 || first > last || length == 0 {
            return Err(QueryError::Invalid("invalid move window"));
        }
        Ok(Self {
            first,
            last,
            length,
            numbering,
            scope,
        })
    }
    pub fn first(self) -> u16 {
        self.first
    }
    pub fn last(self) -> u16 {
        self.last
    }
    pub fn length(self) -> u16 {
        self.length
    }
    pub fn numbering(self) -> MoveNumbering {
        self.numbering
    }
    pub fn scope(self) -> VariationScope {
        self.scope
    }
}
/// Copy the state at a variation's parent position and restore that state
/// on branch entry. Never carry a run from a sibling. Backends supply the
/// counted move label (initial position or move just played).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Persistence {
    run: u16,
    last_ply: Option<u32>,
    start: u32,
}
impl Persistence {
    /// Return a witness at an already observed anchor without extending the run.
    pub fn witness_at(&self, window: Window, ply: u32) -> Option<u32> {
        (self.last_ply == Some(ply) && self.run >= window.length).then_some(self.start)
    }
    pub fn observe(
        &mut self,
        window: Window,
        ply: u32,
        move_number: u32,
        matched: bool,
    ) -> Option<u32> {
        if self.last_ply.and_then(|n| n.checked_add(1)) != Some(ply) {
            self.run = 0;
        }
        self.last_ply = Some(ply);
        let matched =
            matched && (u32::from(window.first)..=u32::from(window.last)).contains(&move_number);
        if matched && self.run == 0 {
            self.start = ply;
        }
        self.run = matcher::persistence(self.run, matched);
        (self.run >= window.length).then_some(self.start)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionSearch {
    pub expression: Expr<BoardAtom>,
    pub window: Window,
}
impl PositionSearch {
    pub fn new(expression: Expr<BoardAtom>, window: Window) -> Result<Self> {
        expression.validate(BoardAtom::validate)?;
        Ok(Self { expression, window })
    }
}
/// Exists(A) AND Exists(B) is independent record-level existence.
/// Exists(A AND B) tests a simultaneous board and one persistence run.
/// NOT Exists(A) means no qualifying witness, not Exists(NOT A).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordAtom {
    Annotation(crate::annotation::Predicate),
    Metadata(MetadataAtom),
    Exists(PositionSearch),
    Terminal(crate::metadata::Ending),
    Extension(crate::extension::Predicate),
}
/// Witnesses are attributed to a compiled existential clause; no arbitrary
/// board is returned for a record-level Boolean expression. Absence and
/// negative existential conclusions have no positive occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessRef<'a> {
    pub clause: u32,
    pub endpoint: OccurrenceRef<'a>,
    pub start_ply: u32,
}
impl WitnessRef<'_> {
    pub fn well_formed(&self) -> bool {
        self.endpoint.well_formed() && self.start_ply <= self.endpoint.ply
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Projection {
    #[default]
    Ids,
    FirstWitnessPerClause,
    AllWitnesses,
}
/// Maximum charged storage for one record's explicitly requested witnesses.
/// This is an in-memory allocation budget, not a wire-format byte count.
pub const MAX_WITNESS_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sort {
    #[default]
    Id,
    YearAscending,
    YearDescending,
    WhiteEloDescending,
    BlackEloDescending,
    StrongestDescending,
    DateAscending,
    DateDescending,
}
impl Sort {
    fn fields(self) -> &'static [Field] {
        use NumberField as N;
        match self {
            Self::Id => &[],
            Self::YearAscending | Self::YearDescending => &[Field::Number(N::Year)],
            Self::WhiteEloDescending => &[Field::Rating(PlayerSide::White, RatingKind::ELO)],
            Self::BlackEloDescending => &[Field::Rating(PlayerSide::Black, RatingKind::ELO)],
            Self::StrongestDescending => &[
                Field::Rating(PlayerSide::White, RatingKind::ELO),
                Field::Rating(PlayerSide::Black, RatingKind::ELO),
            ],
            Self::DateAscending | Self::DateDescending => &[Field::Date],
        }
    }
    /// Missing values last in either direction. Strongest uses twice the
    /// exact average of available positive ratings, then strongest player.
    /// Partial dates compare known components, absent month/day as zero.
    pub fn key(self, id: GameId, view: &impl MetadataView) -> Result<SortKey> {
        fn optional<T>(f: Fact<T>) -> Result<Option<T>> {
            match f {
                Fact::Value(n) => Ok(Some(n)),
                Fact::Missing => Ok(None),
                Fact::Undecodable => Err(QueryError::Undecodable("sort field")),
                Fact::Unsupported => Err(QueryError::Unsupported("sort field")),
            }
        }
        Ok(match self {
            Self::Id => SortKey::by_id(id),
            Self::YearAscending | Self::YearDescending => SortKey::by_year(
                id,
                optional(view.number(NumberField::Year))?,
                if self == Self::YearAscending {
                    Direction::Ascending
                } else {
                    Direction::Descending
                },
            ),
            Self::WhiteEloDescending => SortKey::by_elo(
                id,
                optional(view.rating(PlayerSide::White, RatingKind::ELO))?,
            ),
            Self::BlackEloDescending => SortKey::by_elo(
                id,
                optional(view.rating(PlayerSide::Black, RatingKind::ELO))?,
            ),
            Self::StrongestDescending => SortKey::by_strength(
                id,
                optional(view.rating(PlayerSide::White, RatingKind::ELO))?,
                optional(view.rating(PlayerSide::Black, RatingKind::ELO))?,
            ),
            Self::DateAscending | Self::DateDescending => SortKey::by_date(
                id,
                optional(view.date())?,
                if self == Self::DateAscending {
                    Direction::Ascending
                } else {
                    Direction::Descending
                },
            )?,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    expression: Expr<RecordAtom>,
    eligibility: Eligibility,
    sort: Sort,
    projection: Projection,
    annotation_inventory: Option<crate::annotation::Inventory>,
    state: crate::lifecycle::StateSelection,
}
impl Query {
    pub fn new(expression: Expr<RecordAtom>) -> Self {
        Self {
            expression,
            eligibility: Eligibility::Games,
            sort: Sort::Id,
            projection: Projection::Ids,
            annotation_inventory: None,
            state: crate::lifecycle::StateSelection::Active,
        }
    }
    pub fn with_state(mut self, state: crate::lifecycle::StateSelection) -> Self {
        self.state = state;
        self
    }
    pub fn state(&self) -> crate::lifecycle::StateSelection {
        self.state
    }
    /// Require the exact source inventory, refusing a narrower projection.
    /// With no requirement, annotation atoms search the reader's advertised inventory.
    pub fn with_annotation_inventory(mut self, inventory: crate::annotation::Inventory) -> Self {
        self.annotation_inventory = Some(inventory);
        self
    }
    pub fn required_annotation_inventory(&self) -> Option<crate::annotation::Inventory> {
        self.annotation_inventory
    }
    pub fn with_eligibility(mut self, v: Eligibility) -> Self {
        self.eligibility = v;
        self
    }
    pub fn with_sort(mut self, v: Sort) -> Self {
        self.sort = v;
        self
    }
    pub fn with_projection(mut self, v: Projection) -> Self {
        self.projection = v;
        self
    }
    pub fn eligibility(&self) -> Eligibility {
        self.eligibility
    }
    pub fn sort(&self) -> Sort {
        self.sort
    }
    pub fn projection(&self) -> Projection {
        self.projection
    }
    pub fn expression(&self) -> &Expr<RecordAtom> {
        &self.expression
    }
    /// Inspect referenced fields after validation, allowing adapters to
    /// load optional native attributes only when needed.
    pub fn references(&self, field: Field) -> bool {
        fn has(e: &Expr<RecordAtom>, field: Field) -> bool {
            match e {
                Expr::Atom(RecordAtom::Metadata(m)) => m.fields().any(|f| f == field),
                Expr::All(v) | Expr::Any(v) => v.iter().any(|e| has(e, field)),
                Expr::Not(e) => has(e, field),
                _ => false,
            }
        }
        has(&self.expression, field)
    }
    pub fn references_annotations(&self) -> bool {
        fn has(e: &Expr<RecordAtom>) -> bool {
            match e {
                Expr::Atom(RecordAtom::Annotation(_)) => true,
                Expr::All(v) | Expr::Any(v) => v.iter().any(has),
                Expr::Not(x) => has(x),
                _ => false,
            }
        }
        has(&self.expression)
    }
    pub fn validate(&self) -> Result<()> {
        // Bound expression depth before traversing it for the inventory check.
        self.expression.validate(|a| match a {
            RecordAtom::Annotation(a) => a.validate(),
            RecordAtom::Metadata(m) => m.validate(),
            RecordAtom::Exists(p) => p.expression.validate(BoardAtom::validate),
            RecordAtom::Terminal(_) => Ok(()),
            RecordAtom::Extension(p) => p.validate(),
        })?;
        if self.annotation_inventory.is_some_and(|inventory| {
            inventory == crate::annotation::Inventory::Unspecified || !self.references_annotations()
        }) {
            return Err(QueryError::Invalid("annotation inventory requirement"));
        }
        Ok(())
    }
}

/// Semantic support is separate from acceleration and ownership. Backends
/// implement this check before accessing records, including empty databases.
pub trait Capabilities {
    /// Default inventory searched by annotation predicates without an explicit requirement.
    fn annotation_inventory(&self) -> crate::annotation::Inventory {
        crate::annotation::Inventory::Unspecified
    }
    /// Check both predicate semantics and the required source inventory.
    /// Logical storage is not a proof about the original native source.
    /// Drivers may override this to support multiple inventories or reject
    /// individual predicates. An explicit requirement uses this hook as
    /// the authoritative predicate-and-inventory capability.
    fn supports_annotation_inventory(
        &self,
        predicate: &crate::annotation::Predicate,
        inventory: crate::annotation::Inventory,
    ) -> bool {
        inventory != crate::annotation::Inventory::Unspecified
            && self.annotation_inventory() == inventory
            && self.annotation(predicate)
    }
    /// False until the backend qualifies this precise annotation predicate/scope.
    fn annotation(&self, _predicate: &crate::annotation::Predicate) -> bool {
        false
    }
    fn field(&self, field: Field) -> bool;
    fn eco_scheme(&self, _scheme: EcoScheme) -> bool {
        false
    }
    fn eligibility(&self, scope: Eligibility) -> bool;
    /// Existing active-only drivers never silently include deleted records.
    fn state(&self, state: crate::lifecycle::StateSelection) -> bool {
        state == crate::lifecycle::StateSelection::Active
    }
    fn sort(&self, sort: Sort) -> bool;
    /// No implicit support for new temporal or board semantics.
    fn variation_scope(&self, _scope: VariationScope) -> bool {
        false
    }
    fn board_atom(&self, _atom: &BoardAtom) -> bool {
        false
    }
    /// Validate the exact version, schema and canonical parameters, not just a name.
    fn extension_predicate(&self, _predicate: &crate::extension::Predicate) -> bool {
        false
    }
    fn record_atom(&self, _atom: &RecordAtom) -> bool {
        false
    }
    fn projection(&self, _projection: Projection) -> bool {
        false
    }
}
/// Validate every requested capability, even an unreachable Boolean leaf.
pub fn validate_capabilities(query: &Query, caps: &impl Capabilities) -> Result<()> {
    query.validate()?;
    if !caps.state(query.state)
        || !caps.eligibility(query.eligibility)
        || !caps.sort(query.sort)
        || !caps.projection(query.projection)
        || query.sort.fields().iter().any(|f| !caps.field(*f))
    {
        return Err(QueryError::Unsupported("query scope/sort/projection"));
    }
    query.expression.validate(|atom| {
        if !caps.record_atom(atom) {
            return Err(QueryError::Unsupported("record predicate"));
        }
        match atom {
            RecordAtom::Metadata(MetadataAtom::EcoRange(r))
                if eco_scheme(*r)?.is_some_and(|s| !caps.eco_scheme(s)) =>
            {
                Err(QueryError::Unsupported("ECO extension scheme"))
            }
            RecordAtom::Metadata(m) if !m.fields().all(|f| caps.field(f)) => {
                Err(QueryError::Unsupported("metadata field"))
            }
            RecordAtom::Extension(p) if !caps.extension_predicate(p) => {
                Err(QueryError::Unsupported("extension predicate"))
            }
            RecordAtom::Annotation(p) => match query.required_annotation_inventory() {
                Some(inventory) if !caps.supports_annotation_inventory(p, inventory) => {
                    Err(QueryError::Unsupported("required annotation inventory"))
                }
                None if !caps.annotation(p) => {
                    Err(QueryError::Unsupported("annotation predicate/scope"))
                }
                _ => Ok(()),
            },
            RecordAtom::Exists(p) => {
                if !caps.variation_scope(p.window.scope()) {
                    return Err(QueryError::Unsupported("variation execution"));
                }
                p.expression.validate(|b| {
                    if caps.board_atom(b) {
                        Ok(())
                    } else {
                        Err(QueryError::Unsupported("board predicate"))
                    }
                })
            }
            _ => Ok(()),
        }
    })
}
/// Optional query membership and ranked page execution. A driver does not
/// need to implement witness retrieval. Cancellation composes the per-call
/// token with the enclosing read scope.
pub trait QueryPages: crate::read::Session {
    fn capabilities(&self) -> impl Capabilities + '_;
    fn page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
    ) -> std::result::Result<Page, Self::Error>;
}
/// Independently optional single-record evidence collection.
pub trait QueryWitnesses: crate::read::Session {
    fn witness_capabilities(&self) -> impl Capabilities + '_;
    fn record_witnesses(
        &self,
        id: GameId,
        query: &Query,
        cancel: Cancellation<'_>,
    ) -> std::result::Result<Option<Vec<Witness>>, Self::Error>;
}
/// Convenience bound for a full query session, not another implementation.
pub trait QuerySession: QueryPages + QueryWitnesses {}
impl<T: QueryPages + QueryWitnesses> QuerySession for T {}

/// Shared endpoint move labels derived from the record start, not from
/// mutable post-move board caches. Null moves consume a ply normally.
#[derive(Clone, Copy, Debug)]
pub struct MoveLabels {
    first: u32,
    black: bool,
}
impl MoveLabels {
    pub fn new(start: &Board) -> Self {
        Self {
            first: u32::from(start.fullmove_number()),
            black: start.turn() == Color::Black,
        }
    }
    pub fn at(self, ply: u32, numbering: MoveNumbering) -> u32 {
        let first = if numbering == MoveNumbering::Relative {
            1
        } else {
            self.first
        };
        first
            + if ply == 0 {
                0
            } else {
                (ply - 1 + u32::from(self.black)) / 2
            }
    }
}

/// Owned result evidence is allocated only for requested witness projections.
/// The endpoint path is the native branch path, not an arbitrary board
/// selected after a record matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    pub clause: u32,
    pub game: GameId,
    pub variation: Vec<u32>,
    pub ply: u32,
    pub next: Option<u16>,
    pub start_ply: u32,
}
impl Witness {
    pub fn borrowed(&self) -> WitnessRef<'_> {
        WitnessRef {
            clause: self.clause,
            endpoint: OccurrenceRef {
                game: self.game,
                variation: &self.variation,
                ply: self.ply,
                next: self.next,
            },
            start_ply: self.start_ply,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Snapshot {
    pub source: [u8; 16],
    pub generation: u64,
}
/// Explicit direction for native calendar index keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Ascending,
    Descending,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SortKey {
    missing: bool,
    value: u64,
    tie: u64,
    id: GameId,
}
impl SortKey {
    /// Canonical ID-order key. Native ID indexes need no metadata view.
    #[inline]
    pub const fn by_id(id: GameId) -> Self {
        Self {
            missing: false,
            value: 0,
            tie: 0,
            id,
        }
    }
    #[inline]
    fn from_value(id: GameId, value: Option<u64>, tie: u64, direction: Direction) -> Self {
        let descending = direction == Direction::Descending;
        Self {
            missing: value.is_none(),
            value: value.map_or(0, |n| if descending { u64::MAX - n } else { n }),
            tie: if descending { u64::MAX - tie } else { tie },
            id,
        }
    }
    /// Known native year, or missing. Direction affects known values only.
    #[inline]
    pub fn by_year(id: GameId, year: Option<u32>, direction: Direction) -> Self {
        Self::from_value(id, year.map(u64::from), 0, direction)
    }
    /// One native Elo rating. Zero represents missing; descending order.
    #[inline]
    pub fn by_elo(id: GameId, rating: Option<u32>) -> Self {
        Self::from_value(
            id,
            rating.filter(|&v| v > 0).map(u64::from),
            0,
            Direction::Descending,
        )
    }
    /// Rank by twice the exact mean of available positive ratings, then
    /// strongest individual rating. Zero and absent ratings are missing.
    #[inline]
    pub fn by_strength(id: GameId, white: Option<u32>, black: Option<u32>) -> Self {
        let w = white.filter(|&v| v > 0).map(u64::from);
        let b = black.filter(|&v| v > 0).map(u64::from);
        let value = match (w, b) {
            (Some(w), Some(b)) => Some(w + b),
            (Some(n), None) | (None, Some(n)) => Some(n * 2),
            (None, None) => None,
        };
        Self::from_value(id, value, w.max(b).unwrap_or(0), Direction::Descending)
    }
    /// Valid partial native calendar date, or missing. Malformed known
    /// values are rejected rather than silently made missing.
    #[inline]
    pub fn by_date(id: GameId, date: Option<PartialDate>, direction: Direction) -> Result<Self> {
        if date.is_some_and(|d| !d.valid()) {
            return Err(QueryError::Undecodable("sort date"));
        }
        Ok(Self::from_value(
            id,
            date.map(|d| {
                crate::metadata::date_key(d.year, d.month.unwrap_or(0), d.day.unwrap_or(0)) as u64
            }),
            0,
            direction,
        ))
    }
    pub fn id(self) -> GameId {
        self.id
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    snapshot: Snapshot,
    query: Query,
    opening: Option<ExactPosition>,
    after: SortKey,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRequest {
    limit: usize,
    after: Option<Cursor>,
    exact_total: bool,
}
impl PageRequest {
    pub fn new(limit: usize) -> Result<Self> {
        if !(1..=1000).contains(&limit) {
            return Err(QueryError::Invalid("page size 1..1000"));
        }
        Ok(Self {
            limit,
            after: None,
            exact_total: false,
        })
    }
    /// Exact membership count only: no ranked IDs, cursor or witnesses.
    /// The caller may normalize sort to Id because counting is independent of ranking.
    pub fn count_only() -> Self {
        Self {
            limit: 0,
            after: None,
            exact_total: true,
        }
    }
    pub fn after(mut self, cursor: Cursor) -> Self {
        self.after = Some(cursor);
        self
    }
    /// Number of ranked rows requested; zero denotes a count-only operation.
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn is_count_only(&self) -> bool {
        self.limit == 0
    }
    /// Validate the query and cursor once for a bounded native selection.
    pub fn prepare<'a>(
        &'a self,
        snapshot: Snapshot,
        query: &'a Query,
        opening: Option<&'a ExactPosition>,
    ) -> Result<PreparedPage<'a>> {
        self.validated_boundary(snapshot, query, opening)?;
        Ok(PreparedPage {
            request: self,
            snapshot,
            query,
            opening,
        })
    }
    /// Validate the complete binding before a native ordered scan. The returned
    /// canonical key is an exclusive lower bound, including the ID tie-breaker.
    /// Exact totals still describe the whole selection, not the suffix.
    pub fn validated_boundary(
        &self,
        snapshot: Snapshot,
        query: &Query,
        opening: Option<&ExactPosition>,
    ) -> Result<Option<SortKey>> {
        query.validate()?;
        if self.is_count_only() && self.after.is_some() {
            return Err(QueryError::Invalid(
                "count-only request cannot resume a cursor",
            ));
        }
        if let Some(c) = &self.after {
            if c.snapshot != snapshot {
                return Err(QueryError::StaleCursor);
            }
            if c.query != *query || c.opening.as_ref() != opening {
                return Err(QueryError::CursorQueryMismatch);
            }
            Ok(Some(c.after))
        } else {
            Ok(None)
        }
    }
    /// Finish an independently executed, ordered native selection.
    pub fn finish_ordered(
        &self,
        snapshot: Snapshot,
        query: &Query,
        opening: Option<&ExactPosition>,
        keys: &[SortKey],
        more: bool,
        exact_total: Option<u64>,
    ) -> Result<Page> {
        self.prepare(snapshot, query, opening)?.finish_ordered(
            keys.iter().copied(),
            more,
            exact_total,
        )
    }
    /// Whether the request requires an exact complete membership count.
    pub fn wants_total(&self) -> bool {
        self.exact_total
    }
    pub fn with_total(mut self) -> Self {
        self.exact_total = true;
        self
    }
}
/// Validated cold-path cursor binding for independently executed pages.
pub struct PreparedPage<'a> {
    request: &'a PageRequest,
    snapshot: Snapshot,
    query: &'a Query,
    opening: Option<&'a ExactPosition>,
}
impl PreparedPage<'_> {
    #[inline]
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    pub fn boundary(&self) -> Option<SortKey> {
        self.request.after.as_ref().map(|c| c.after)
    }
    pub fn finish_ordered(
        self,
        keys: impl ExactSizeIterator<Item = SortKey>,
        more: bool,
        exact_total: Option<u64>,
    ) -> Result<Page> {
        let n = keys.len();
        let limit = self.request.limit;
        if n > limit
            || (more && (n == 0 || n != limit))
            || exact_total.is_some() != self.request.exact_total
            || exact_total.is_some_and(|total| total < n as u64 || (more && total <= n as u64))
        {
            return Err(QueryError::Invalid("native ordered page"));
        }
        let mut previous = self.boundary();
        let mut ids = Vec::with_capacity(n);
        for key in keys {
            if ids.len() >= n
                || previous.is_some_and(|p| key <= p)
                || (key.missing && key.value != 0)
                || (self.query.sort == Sort::Id && (key.missing || key.value != 0 || key.tie != 0))
            {
                return Err(QueryError::Invalid("native ordered page"));
            }
            previous = Some(key);
            ids.push(key.id);
        }
        if ids.len() != n {
            return Err(QueryError::Invalid("native ordered page length"));
        }
        let next = if more {
            Some(Cursor {
                snapshot: self.snapshot,
                query: self.query.clone(),
                opening: self.opening.cloned(),
                after: previous.expect("nonempty validated page"),
            })
        } else {
            None
        };
        Ok(Page {
            ids,
            next,
            exact_total,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub ids: Vec<GameId>,
    pub next: Option<Cursor>,
    pub exact_total: Option<u64>,
}
/// Exact statistics for one continuation bucket. Each eligible record
/// contributes once at its first mainline occurrence. None is the terminal
/// continuation, not a null move; null moves retain their moves2 word.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExplorerStats {
    pub count: u64,
    pub white_wins: u64,
    pub black_wins: u64,
    pub draws: u64,
    pub both_lost: u64,
    pub unfinished: u64,
    pub unscored: u64,
    pub rating_sum: [u64; 2],
    pub rating_count: [u64; 2],
}
#[inline]
fn add(v: &mut u64, n: u64) -> Result<()> {
    *v = v.checked_add(n).ok_or(QueryError::ResourceLimit)?;
    Ok(())
}
impl ExplorerStats {
    /// Accumulate one qualifying record, independent of the generic evaluator.
    /// A failed observation may modify this accumulator; discard it on error.
    pub fn observe(&mut self, view: &impl MetadataView) -> Result<()> {
        add(&mut self.count, 1)?;
        let counter = match view.score() {
            Fact::Value(Score::WhiteWin) => &mut self.white_wins,
            Fact::Value(Score::BlackWin) => &mut self.black_wins,
            Fact::Value(Score::Draw) => &mut self.draws,
            Fact::Value(Score::BothLost) => &mut self.both_lost,
            Fact::Value(Score::Unfinished) => &mut self.unfinished,
            Fact::Missing => &mut self.unscored,
            Fact::Undecodable => return Err(QueryError::Undecodable("explorer score")),
            Fact::Unsupported => return Err(QueryError::Unsupported("explorer score")),
        };
        add(counter, 1)?;
        for (i, f) in [PlayerSide::White, PlayerSide::Black]
            .into_iter()
            .enumerate()
        {
            match view.rating(f, RatingKind::ELO) {
                Fact::Value(v) if v > 0 => {
                    add(&mut self.rating_sum[i], u64::from(v))?;
                    add(&mut self.rating_count[i], 1)?;
                }
                Fact::Value(_) | Fact::Missing => {}
                Fact::Undecodable => return Err(QueryError::Undecodable("explorer rating")),
                Fact::Unsupported => return Err(QueryError::Unsupported("explorer rating")),
            }
        }
        Ok(())
    }
}
/// Full exact aggregate over the selected snapshot, plus a bounded stable
/// ranked ID page over the same matching records. Pagination never changes
/// the aggregate or its total. Cursor binds target, metadata query and snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerRow {
    pub id: GameId,
    pub ply: u32,
    pub next: Option<u16>,
}
/// Aggregate identity excludes ranking and pagination. Consumers may retain
/// these owned statistics while the same source/snapshot/filter/target holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningStatistics {
    pub snapshot: Snapshot,
    pub selection: Query,
    pub target: ExactPosition,
    pub continuations: BTreeMap<Option<u16>, ExplorerStats>,
    pub total: u64,
}
impl OpeningStatistics {
    pub fn matches(&self, snapshot: Snapshot, query: &Query, target: &ExactPosition) -> bool {
        self.snapshot == snapshot
            && self.selection.sort == Sort::Id
            && self.selection.expression == query.expression
            && self.selection.eligibility == query.eligibility
            && self.selection.projection == query.projection
            && self.selection.annotation_inventory == query.annotation_inventory
            && self.selection.state == query.state
            && &self.target == target
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningRows {
    pub snapshot: Snapshot,
    pub rows: Vec<ExplorerRow>,
    pub page: Page,
}
/// Borrowed cancellation; checked before validation/IO and between records,
/// and by native replay at its usual bounded polling points.
#[derive(Clone, Copy, Default)]
pub struct Cancellation<'a>(pub Option<&'a (dyn Fn() -> bool + Sync)>);
impl Cancellation<'_> {
    pub fn check(self) -> Result<()> {
        if self.0.is_some_and(|f| f()) {
            Err(QueryError::Cancelled)
        } else {
            Ok(())
        }
    }
}
