//! Native first-mainline-occurrence opening explorer. No owned record,
//! generic aggregate collector or ranked heap is required for ID order.
use crate::{
    codec::{self, Event, IndexRecord, Names},
    metadata_projection::{HeaderView, HeaderView5},
    search,
};
use chessdb::{
    GameId,
    query::{
        Cancellation, ExactPosition, Expr, Projection, Query, QueryError, RecordAtom, Result, Truth,
    },
};
use chessdb_exec::query::CompiledMetadata;
pub(crate) enum Selection {
    All,
    None,
    Date(search::DateSelection),
    Metadata(CompiledMetadata),
    BodyMetadata(CompiledMetadata),
}
impl Selection {
    pub fn new(query: &Query) -> Result<Self> {
        Self::compile(query)
    }
    pub fn new5(query: &Query) -> Result<Self> {
        Self::compile(query)
    }
    fn compile(query: &Query) -> Result<Self> {
        chessdb::query::validate_capabilities(query, &search::MainlineCaps)?;
        if query.projection() != Projection::Ids {
            return Err(QueryError::Unsupported("opening projection"));
        }
        query.expression().validate(|a| {
            if matches!(a, RecordAtom::Metadata(_)) {
                Ok(())
            } else {
                Err(QueryError::Unsupported(
                    "opening selection requires metadata",
                ))
            }
        })?;
        if matches!(query.expression(), Expr::True) {
            return Ok(Self::All);
        }
        if matches!(query.expression(), Expr::False) {
            return Ok(Self::None);
        }
        if let Some(date) = search::DateSelection::compile_validated(query)? {
            return Ok(Self::Date(date));
        }
        let plan = CompiledMetadata::new(query, &search::MainlineCaps)?;
        Ok(if search::needs_exact_plies(query) {
            Self::BodyMetadata(plan)
        } else {
            Self::Metadata(plan)
        })
    }
    pub fn accepts(&self, h: IndexRecord<'_>, names: &Names, scratch: &mut String) -> Result<bool> {
        if h.flags() & 8 != 0 {
            return Ok(false);
        }
        match self {
            Self::All => Ok(true),
            Self::None => Ok(false),
            Self::Date(date) => date.evaluate(h),
            Self::Metadata(plan) => {
                Ok(plan.evaluate(&HeaderView::new(h, names), scratch)? == Truth::Yes)
            }
            Self::BodyMetadata(_) => {
                Err(QueryError::Backend("SCID opening body selection required"))
            }
        }
    }
    pub fn accepts5(&self, h: &HeaderView5<'_>, scratch: &mut String) -> Result<bool> {
        if h.state() != chessdb::lifecycle::RecordState::Active {
            return Ok(false);
        }
        match self {
            Self::All => Ok(true),
            Self::None => Ok(false),
            Self::Metadata(plan) => Ok(plan.evaluate(h, scratch)? == Truth::Yes),
            Self::Date(date) => date.evaluate(h.row()),
            Self::BodyMetadata(_) => {
                Err(QueryError::Backend("SCID opening body selection required"))
            }
        }
    }
    pub fn needs_body(&self) -> bool {
        matches!(self, Self::BodyMetadata(_))
    }
    pub fn accepts_body(
        &self,
        header: &impl chessdb::metadata::MetadataView,
        scratch: &mut String,
        count: impl FnMut() -> Result<u32>,
    ) -> Result<bool> {
        let Self::BodyMetadata(plan) = self else {
            return Err(QueryError::Backend("SCID opening body selection"));
        };
        Ok(search::evaluate_exact_metadata(plan, header, scratch, count)? == Truth::Yes)
    }
}
pub(crate) fn first(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<false, false, false, _>(
        body,
        false,
        target,
        scratch,
        cancel,
        &mut 0,
        |ply, next| chessdb::query::ExplorerRow { id, ply, next },
    )
}
pub(crate) fn first_certified(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<true, false, false, _>(
        body,
        false,
        target,
        scratch,
        cancel,
        &mut 0,
        |ply, next| chessdb::query::ExplorerRow { id, ply, next },
    )
}
pub(crate) fn first5(
    id: GameId,
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<false, true, false, _>(
        body,
        chess960,
        target,
        scratch,
        cancel,
        &mut 0,
        |ply, next| chessdb::query::ExplorerRow { id, ply, next },
    )
}
pub(crate) fn first_certified5(
    id: GameId,
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<true, true, false, _>(
        body,
        chess960,
        target,
        scratch,
        cancel,
        &mut 0,
        |ply, next| chessdb::query::ExplorerRow { id, ply, next },
    )
}
/// Membership only: exactly the same mainline positions as first5,
/// but no continuation row construction. Full validation is mandatory
/// unless the caller holds a verified immutable reachability certificate.
pub(crate) fn contains5(
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
    certified: bool,
) -> Result<bool> {
    cancel.check()?;
    let mut hit = false;
    let mut observe = |event: Event<'_, '_>| {
        if !hit {
            match event {
                Event::Start { board, .. }
                | Event::Move {
                    depth: 0, board, ..
                } => hit = target.holds(board),
                _ => {}
            }
        }
        hit
    };
    let stop = cancel.0.map(|f| f as &dyn Fn() -> bool);
    let decoded = if certified {
        codec::scan_post_boards_prefix_variant::<true>(body, scratch, chess960, stop, observe)
    } else {
        codec::scan_post_boards_variant::<true>(body, scratch, chess960, stop, |event| {
            observe(event);
        })
    };
    decoded.map_err(opening_decode_error)?;
    cancel.check()?;
    Ok(hit)
}
fn opening_decode_error(e: codec::Error) -> QueryError {
    match e {
        codec::Error::ResourceLimit => QueryError::ResourceLimit,
        codec::Error::Cancelled => QueryError::Cancelled,
        codec::Error::UnsupportedVariant => QueryError::Unsupported("SCID variant"),
        _ => QueryError::Undecodable("SCID game"),
    }
}
/// Use the same first-occurrence state machine and cancellation/error order
/// as the continuation visitor, but specialize its output to unit.
pub(crate) fn contains_with_continuation_poll5(
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
    certified: bool,
) -> Result<bool> {
    let result = if certified {
        first_impl::<true, true, false, _>(
            body,
            chess960,
            target,
            scratch,
            cancel,
            &mut 0,
            |_, _| (),
        )
    } else {
        first_impl::<false, true, false, _>(
            body,
            chess960,
            target,
            scratch,
            cancel,
            &mut 0,
            |_, _| (),
        )
    };
    result.map(|r| r.is_some())
}
/// A count-dependent opening filter must validate the entire suffix. Reuse
/// that same scan to remember its first occurrence and continuation.
pub(crate) fn first_and_count<const SI5: bool>(
    id: GameId,
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<(Option<chessdb::query::ExplorerRow>, u32)> {
    let mut count = 0;
    let row = first_impl::<false, SI5, true, _>(
        body,
        chess960,
        target,
        scratch,
        cancel,
        &mut count,
        |ply, next| chessdb::query::ExplorerRow { id, ply, next },
    )?;
    Ok((row, count))
}
fn first_impl<const CERTIFIED: bool, const SI5: bool, const COUNT: bool, T>(
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
    count: &mut u32,
    mut output: impl FnMut(u32, Option<u16>) -> T,
) -> Result<Option<T>> {
    let mut hit = None;
    let mut pending = None;
    let mut cancelled = false;
    let mut observe = |event: Event<'_, '_>| {
        if cancelled {
            return false;
        }
        if cancel.check().is_err() {
            cancelled = true;
            return false;
        }
        if COUNT && let Event::Move { depth: 0, ply, .. } = event {
            *count = ply;
        }
        if hit.is_some() {
            return true;
        }
        match event {
            Event::Start { board, .. } => {
                if target.holds(board) {
                    pending = Some(0u32);
                }
            }
            Event::Move {
                depth: 0,
                board,
                word,
                ply,
                ..
            } => {
                if let Some(at_ply) = pending.take() {
                    hit = Some(output(at_ply, Some(word.word())));
                } else if target.holds(board) {
                    pending = Some(ply);
                }
            }
            Event::CommentBytes { .. } => {
                if let Some(at_ply) = pending.take() {
                    hit = Some(output(at_ply, None));
                }
            }
            _ => {}
        }
        hit.is_some()
    };
    let stop = cancel.0.map(|f| f as &dyn Fn() -> bool);
    let decoded = if CERTIFIED {
        codec::scan_post_boards_prefix_variant::<SI5>(body, scratch, chess960, stop, observe)
    } else {
        codec::scan_post_boards_variant::<SI5>(body, scratch, chess960, stop, |event| {
            observe(event);
        })
    };
    decoded.map_err(opening_decode_error)?;
    cancel.check()?;
    if cancelled {
        return Err(QueryError::Cancelled);
    }
    Ok(hit)
}

/// Owned, snapshot-bound prepared opening explorer handle transferable across `Database::read` scopes.
#[derive(Clone, Debug)]
pub struct PreparedOpening(pub(crate) chessdb_exec::query::PreparedOpeningRows);
impl chessdb::read::PreparedOpening for PreparedOpening {
    fn snapshot(&self) -> chessdb::query::Snapshot {
        self.0.snapshot()
    }
    fn selection(&self) -> &chessdb::query::Query {
        self.0.selection()
    }
    fn target(&self) -> &chessdb::query::ExactPosition {
        self.0.target()
    }
    fn retained_bytes(&self) -> usize {
        self.0.retained_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn si5_count_membership_matches_rows_and_rejects_malformed_suffix() {
        let mut scratch = codec::Scratch::default();
        let cancel = Cancellation::default();
        for target in [
            ExactPosition::from_board(&gigachess::Board::startpos()),
            ExactPosition::from_board(
                &gigachess::fen::parse_fen(
                    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                )
                .unwrap(),
            ),
        ] {
            for body in [
                &[0, 0, 15][..],
                &[0, 0, 0xcf, 0xcf, 15],
                &[0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15],
                &[0, 0, 0xcf],
                &[0, 0, 14, 15],
            ] {
                let expected = first5(GameId(0), body, false, &target, &mut scratch, cancel)
                    .map(|r| r.is_some());
                let actual = contains5(body, false, &target, &mut scratch, cancel, false);
                assert_eq!(actual, expected);
                if let Ok(expected) = expected {
                    assert_eq!(
                        contains5(body, false, &target, &mut scratch, cancel, true),
                        Ok(expected)
                    );
                }
            }
        }
        let stopped = || true;
        assert_eq!(
            contains5(
                &[0, 0, 15],
                false,
                &ExactPosition::from_board(&gigachess::Board::startpos()),
                &mut scratch,
                Cancellation(Some(&stopped)),
                false
            ),
            Err(QueryError::Cancelled)
        );
    }
    #[test]
    fn unit_output_preserves_continuation_polling_and_error_order() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let mut long = vec![0; 140];
        long.push(15);
        let targets = [
            ExactPosition::from_board(&gigachess::Board::startpos()),
            ExactPosition::from_board(
                &gigachess::fen::parse_fen(
                    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                )
                .unwrap(),
            ),
            ExactPosition::from_board(
                &gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
            ),
        ];
        let mut scratch = codec::Scratch::default();
        for target in &targets {
            for body in [
                &[0, 0, 15][..],
                &[0, 0, 0xcf, 0xcf, 15],
                &[0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15],
                &long,
                &[0, 0, 0xcf],
                &[0, 0, 14, 15],
            ] {
                let valid = first5(
                    GameId(0),
                    body,
                    false,
                    target,
                    &mut scratch,
                    Cancellation::default(),
                )
                .is_ok();
                for certified in [false, true] {
                    if certified && !valid {
                        continue;
                    }
                    // Deterministic cancellation at each successive poll, including
                    // during variations, after hit, and before malformed suffix.
                    for limit in 0..160 {
                        let calls = AtomicUsize::new(0);
                        let stop = || calls.fetch_add(1, Ordering::Relaxed) >= limit;
                        let cancel = Cancellation(Some(&stop));
                        let expected = if certified {
                            first_certified5(GameId(0), body, false, target, &mut scratch, cancel)
                        } else {
                            first5(GameId(0), body, false, target, &mut scratch, cancel)
                        }
                        .map(|r| r.is_some());
                        let expected_polls = calls.swap(0, Ordering::Relaxed);
                        let actual = contains_with_continuation_poll5(
                            body,
                            false,
                            target,
                            &mut scratch,
                            cancel,
                            certified,
                        );
                        assert_eq!(actual, expected, "limit {limit} certified {certified}");
                        assert_eq!(calls.load(Ordering::Relaxed), expected_polls);
                    }
                }
            }
        }
    }
    #[test]
    fn validated_prefix_preserves_rows_and_full_path_rejects_corruption() {
        let target = ExactPosition::from_board(&gigachess::Board::startpos());
        let mut scratch = codec::Scratch::default();
        let cancel = Cancellation::default();
        for body in [
            &[0, 0, 15][..],
            &[0, 0, 0xcf, 0xcf, 15],
            &[0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15],
        ] {
            let full = first(GameId(0), body, &target, &mut scratch, cancel).unwrap();
            assert_eq!(
                first_certified(GameId(0), body, &target, &mut scratch, cancel).unwrap(),
                full
            );
        }
        // Uncertified callers still validate the entire body even if the
        // desired first occurrence has already been observed.
        assert!(first(GameId(0), &[0, 0, 0xcf], &target, &mut scratch, cancel).is_err());
        let stopped = || true;
        assert_eq!(
            first_certified(
                GameId(0),
                &[0, 0, 0xcf, 15],
                &target,
                &mut scratch,
                Cancellation(Some(&stopped))
            ),
            Err(QueryError::Cancelled)
        );
        assert!(
            first(GameId(0), &[0, 0, 15], &target, &mut scratch, cancel)
                .unwrap()
                .is_some()
        );
    }
}
