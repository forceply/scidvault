//! Native first-mainline-occurrence opening explorer. No owned record,
//! generic aggregate collector or ranked heap is required for ID order.
use crate::{
    codec::{self, Event, IndexRecord, Names},
    metadata_projection::HeaderView,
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
}
impl Selection {
    pub fn new(query: &Query) -> Result<Self> {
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
        Ok(Self::Metadata(CompiledMetadata::new(
            query,
            &search::MainlineCaps,
        )?))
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
        }
    }
}
/// Count-only membership retains opening-specific error context while
/// using the same full-validation replay as an unbounded exact query.
pub(crate) fn membership(
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<bool> {
    search::native_exact_body(body, target, scratch, cancel).map_err(|error| match error {
        QueryError::Undecodable(_) => QueryError::Undecodable("SCID game"),
        other => other,
    })
}

pub(crate) fn first(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<false>(id, body, target, scratch, cancel)
}
pub(crate) fn first_certified(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<true>(id, body, target, scratch, cancel)
}
fn first_impl<const CERTIFIED: bool>(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    let mut hit = None;
    // The physical scanner polls at entry, every 64 bytes, and before
    // either complete or certified-prefix success. This visitor has no
    // external effects and publishes a row only after successful scanning.
    // Do not dispatch a second cancellation callback for every move.
    let mut observe = |event: Event<'_, '_>| {
        if hit.is_some() {
            return true;
        }
        match event {
            Event::Move {
                depth: 0,
                before,
                word,
                ply,
                ..
            } if target.holds(before) => {
                hit = Some(chessdb::query::ExplorerRow {
                    id,
                    ply: ply - 1,
                    next: Some(word.word()),
                })
            }
            Event::CommentBytes { board, ply, .. } if target.holds(board) => {
                hit = Some(chessdb::query::ExplorerRow {
                    id,
                    ply,
                    next: None,
                })
            }
            _ => {}
        }
        hit.is_some()
    };
    let stop = cancel.0.map(|f| f as &dyn Fn() -> bool);
    let decoded = if CERTIFIED {
        codec::scan_validated_prefix(body, scratch, stop, observe)
    } else {
        codec::scan_cancelable(body, scratch, stop, |event| {
            observe(event);
        })
    };
    decoded.map_err(|e| match e {
        codec::Error::ResourceLimit => QueryError::ResourceLimit,
        codec::Error::Cancelled => QueryError::Cancelled,
        codec::Error::UnsupportedVariant => QueryError::Unsupported("SCID variant"),
        _ => QueryError::Undecodable("SCID game"),
    })?;
    cancel.check()?;
    Ok(hit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn membership_and_continuation_agree_with_full_validation_and_cancel() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let positions = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2",
            "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
        ];
        let mut scratch = codec::Scratch::default();
        for fen in positions {
            let target = ExactPosition::from_board(&gigachess::fen::parse_fen(fen).unwrap());
            for body in [
                &[0, 0, 15][..],
                &[0, 0, 0xcf, 0xcf, 15],
                &[0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15],
                &[0, 0, 0xcf],
                &[0, 0, 0xcf, 13, 0xbf, 15],
            ] {
                let count = membership(body, &target, &mut scratch, Cancellation::default());
                let row = first(
                    GameId(0),
                    body,
                    &target,
                    &mut scratch,
                    Cancellation::default(),
                )
                .map(|r| r.is_some());
                assert_eq!(count, row, "{fen} {body:?}");
            }
        }
        let target = ExactPosition::from_board(&gigachess::Board::startpos());
        for certified in [false, true] {
            let polls = AtomicUsize::new(0);
            let stop = || polls.fetch_add(1, Ordering::Relaxed) >= 1;
            let cancel = Cancellation(Some(&stop));
            let body = &[0, 0, 0xcf, 15];
            let result = if certified {
                first_certified(GameId(0), body, &target, &mut scratch, cancel)
            } else {
                first(GameId(0), body, &target, &mut scratch, cancel)
            };
            assert_eq!(result, Err(QueryError::Cancelled));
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
