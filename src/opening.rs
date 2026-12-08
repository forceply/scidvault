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
        Cancellation, CompiledMetadata, ExactPosition, Expr, Projection, Query, QueryError,
        RecordAtom, Result, Truth,
    },
};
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
pub(crate) fn first(
    id: GameId,
    body: &[u8],
    target: &ExactPosition,
    scratch: &mut codec::Scratch,
    cancel: Cancellation<'_>,
) -> Result<Option<chessdb::query::ExplorerRow>> {
    let mut hit = None;
    let mut cancelled = false;
    codec::scan_cancelable(
        body,
        scratch,
        cancel.0.map(|f| f as &dyn Fn() -> bool),
        |event| {
            if cancelled {
                return;
            }
            if cancel.check().is_err() {
                cancelled = true;
                return;
            }
            if hit.is_some() {
                return;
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
        },
    )
    .map_err(|e| match e {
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
