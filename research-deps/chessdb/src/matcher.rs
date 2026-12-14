//! Lightweight board matching and persistence primitives.
use gigachess::{Board, Color, Role};
/// One counted-position transition; callers restore run on branch entry.
/// The move label is the move just played, not the board's next fullmove.
#[inline]
pub fn persistence(run: u16, matched: bool) -> u16 {
    if matched { run.saturating_add(1) } else { 0 }
}

/// Shared pure bitboard predicates. Role/colour selection is native to caller.
#[inline]
pub fn material_holds(board: &Board, color: Color, role: Role, min: u8, max: u8) -> bool {
    let n = board.piece_bb(color, role).count_ones();
    n >= u32::from(min) && n <= u32::from(max)
}
#[inline]
pub fn pawns_hold(board: &Board, color: Color, expected: Option<u64>) -> bool {
    expected.is_none_or(|p| p == board.piece_bb(color, Role::Pawn))
}
