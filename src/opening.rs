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
    pub fn accepts5(&self, h: &HeaderView5<'_>, scratch: &mut String) -> Result<bool> {
        if h.state() != chessdb::lifecycle::RecordState::Active {
            return Ok(false);
        }
        match self {
            Self::All => Ok(true),
            Self::None => Ok(false),
            Self::Metadata(plan) => Ok(plan.evaluate(h, scratch)? == Truth::Yes),
            Self::Date(date) => date.evaluate(h.row()),
        }
    }
}
pub(crate) fn first(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<false, false>(id, body, false, target, scratch, cancel)
}
pub(crate) fn first_certified(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<true, false>(id, body, false, target, scratch, cancel)
}
pub(crate) fn first5(
    id: GameId,
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<false, true>(id, body, chess960, target, scratch, cancel)
}
pub(crate) fn first_certified5(
    id: GameId,
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    first_impl::<true, true>(id, body, chess960, target, scratch, cancel)
}
fn first_impl<const CERTIFIED: bool, const SI5: bool>(
    id: GameId,
    body: &[u8],
    chess960: bool,
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    let mut hit = None;
    let mut cancelled = false;
    let mut observe = |event: Event<'_, '_>| {
        if cancelled {
            return false;
        }
        if cancel.check().is_err() {
            cancelled = true;
            return false;
        }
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
        codec::scan_validated_prefix_variant::<SI5>(body, scratch, chess960, stop, observe)
    } else {
        codec::scan_variant_cancelable::<SI5>(body, scratch, chess960, stop, |event| {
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
    if cancelled {
        return Err(QueryError::Cancelled);
    }
    Ok(hit)
}

#[cfg(test)]
mod tests {
    use super::*;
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
