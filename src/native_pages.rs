//! Native ID-ordered header execution. Shared query/cursor/record semantics,
//! native selection, no ReplayPlan or generic ranking for supported shapes.
//! Internal only: caller supplies an immutable source identity and scope.
use crate::{
    codec::{Index, Names},
    metadata_projection::HeaderView,
    postings::{self, FoldedNames, Postings},
    search::{self, DateSelection},
};
use chessdb::{
    GameId,
    metadata::TextField,
    query::{
        Cancellation, Expr, MetadataAtom, Page, PageRequest, Projection, Query, QueryError,
        RecordAtom, Result, Snapshot, Sort,
    },
    text::TextMatch,
};

/// Owned, immutable, source-bound acceleration arrays. No borrowed source
/// pointers or on-disk cache; the driver owns the source lifetime.
pub(crate) struct Accelerator {
    postings: Postings,
    folded: [Option<FoldedNames>; 2],
}
impl Accelerator {
    pub fn build(
        index: &Index<'_>,
        names: &Names,
        max_bytes: usize,
        cancel: Cancellation<'_>,
    ) -> Result<Self> {
        let postings = Postings::build(index, names, max_bytes, cancel)?;
        let mut remaining = max_bytes
            .checked_sub(postings.bytes())
            .ok_or(QueryError::ResourceLimit)?;
        let mut folded: [Option<FoldedNames>; 2] = [None, None];
        for (kind, slot) in folded.iter_mut().enumerate() {
            match FoldedNames::build(names, kind, remaining, cancel) {
                Ok(Some(index)) => {
                    remaining = remaining
                        .checked_sub(index.bytes())
                        .ok_or(QueryError::ResourceLimit)?;
                    *slot = Some(index);
                }
                Ok(None) | Err(QueryError::ResourceLimit) => {}
                Err(e) => return Err(e),
            }
        }
        cancel.check()?;
        Ok(Self { postings, folded })
    }
    pub fn bytes(&self) -> usize {
        self.postings.bytes()
            + self
                .folded
                .iter()
                .flatten()
                .map(FoldedNames::bytes)
                .sum::<usize>()
    }
}
pub(crate) struct HeaderEngine<'s, 'data> {
    index: &'s Index<'data>,
    names: &'s Names,
    snapshot: Snapshot,
    accelerator: Option<Accelerator>,
}
impl<'s, 'data> HeaderEngine<'s, 'data> {
    pub fn new(index: &'s Index<'data>, names: &'s Names, snapshot: Snapshot) -> Self {
        Self {
            index,
            names,
            snapshot,
            accelerator: None,
        }
    }
    pub fn build_postings(&mut self, max_bytes: usize, cancel: Cancellation<'_>) -> Result<()> {
        self.accelerator = Some(Accelerator::build(
            self.index, self.names, max_bytes, cancel,
        )?);
        Ok(())
    }
    pub fn accelerator_bytes(&self) -> usize {
        self.accelerator.as_ref().map_or(0, Accelerator::bytes)
    }
    /// Returns None only when the native path is not applicable; never use
    /// it to hide a query error, corrupt header, or cancellation.
    pub fn page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Page>> {
        self.page_with_accelerator(query, request, cancel, self.accelerator.as_ref())
    }
    pub fn page_with_accelerator(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
        accelerator: Option<&Accelerator>,
    ) -> Result<Option<Page>> {
        cancel.check()?;
        chessdb::query::validate_capabilities(query, &search::MainlineCaps)?;
        if query.projection() != Projection::Ids || query.sort() != Sort::Id {
            return Ok(None);
        }
        let boundary = request.validated_boundary(self.snapshot, query, None)?;
        let after = boundary.map(|b| b.id().0);
        if let Some(date) = DateSelection::compile_validated(query)? {
            let start = if request.wants_total() {
                0
            } else {
                after.map_or(0, |id| {
                    usize::try_from(id.saturating_add(1)).unwrap_or(usize::MAX)
                })
            };
            let mut keys = Vec::new();
            keys.try_reserve_exact(request.limit())
                .map_err(|_| QueryError::ResourceLimit)?;
            let mut total = 0u64;
            let mut more = false;
            for id in start..self.index.len() {
                cancel.check()?;
                let h = self
                    .index
                    .view(id)
                    .ok_or(QueryError::Undecodable("SCID header"))?;
                if !date.evaluate(h)? {
                    continue;
                }
                if request.wants_total() {
                    total += 1;
                }
                if request.is_count_only() || after.is_some_and(|a| id as u64 <= a) {
                    continue;
                }
                if keys.len() == request.limit() {
                    more = true;
                    if !request.wants_total() {
                        break;
                    }
                } else {
                    keys.push(Sort::Id.key(GameId(id as u64), &HeaderView::new(h, self.names))?);
                }
            }
            cancel.check()?;
            return request
                .finish_ordered(
                    self.snapshot,
                    query,
                    None,
                    &keys,
                    more,
                    request.wants_total().then_some(total),
                )
                .map(Some);
        }
        let Some(Accelerator { postings, folded }) = accelerator else {
            return Ok(None);
        };
        let Some((kind, value, mode)) = name_shape(query.expression()) else {
            return Ok(None);
        };
        let unique = if mode == TextMatch::Exact
            && let Some(folded) = &folded[kind]
        {
            let Some(id) = folded.exact_unique(value)? else {
                return Ok(None);
            };
            id
        } else {
            let Some(ids) = postings::resolve(self.names, kind, value, mode)? else {
                return Ok(None);
            };
            if ids.len() > 1 {
                return Ok(None);
            }
            ids.first().copied()
        };
        let list = unique.map_or(&[][..], |id| {
            if kind == 0 {
                postings.player(id)
            } else {
                postings.event(id)
            }
        });
        let start = list.partition_point(|&id| after.is_some_and(|a| u64::from(id) <= a));
        let slice = &list[start..];
        let mut keys = Vec::new();
        let n = request.limit().min(slice.len());
        keys.try_reserve_exact(n)
            .map_err(|_| QueryError::ResourceLimit)?;
        for &id in &slice[..n] {
            cancel.check()?;
            let h = self
                .index
                .view(id as usize)
                .ok_or(QueryError::Undecodable("SCID posting"))?;
            keys.push(Sort::Id.key(GameId(u64::from(id)), &HeaderView::new(h, self.names))?);
        }
        cancel.check()?;
        request
            .finish_ordered(
                self.snapshot,
                query,
                None,
                &keys,
                !request.is_count_only() && slice.len() > n,
                request.wants_total().then_some(list.len() as u64),
            )
            .map(Some)
    }
}
fn text_atom(expr: &Expr<RecordAtom>) -> Option<(TextField, &str, TextMatch)> {
    if let Expr::Atom(RecordAtom::Metadata(MetadataAtom::Text { field, value, mode })) = expr {
        Some((*field, value, *mode))
    } else {
        None
    }
}
fn name_shape(expr: &Expr<RecordAtom>) -> Option<(usize, &str, TextMatch)> {
    if let Some((TextField::Event, v, m)) = text_atom(expr) {
        return Some((1, v, m));
    }
    if let Expr::Any(atoms) = expr
        && atoms.len() == 2
    {
        let (a, v, m) = text_atom(&atoms[0])?;
        let (b, w, n) = text_atom(&atoms[1])?;
        if matches!(
            (a, b),
            (TextField::White, TextField::Black) | (TextField::Black, TextField::White)
        ) && v == w
            && m == n
        {
            return Some((0, v, m));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::metadata::{DateRange, PartialDate};
    fn index() -> Vec<u8> {
        let mut raw = vec![0u8; 182];
        raw[..8].copy_from_slice(b"Scid.si\0");
        raw[8..10].copy_from_slice(&400u16.to_be_bytes());
        raw[16] = 8;
        for i in 0..8 {
            let mut row = [0u8; 47];
            let year = if i % 2 == 0 { 2000u32 } else { 1999 };
            row[25..29].copy_from_slice(&(year << 9).to_be_bytes());
            if i == 2 {
                row[8] = 8;
            }
            raw.extend(row);
        }
        raw
    }
    #[test]
    fn ordered_date_pages_count_and_binding() {
        let raw = index();
        let index = Index::parse(&raw).unwrap();
        let names = Names::default();
        let snapshot = Snapshot {
            source: [1; 16],
            generation: 1,
        };
        let engine = HeaderEngine::new(&index, &names, snapshot);
        let range = DateRange {
            from: Some(PartialDate {
                year: 2000,
                month: None,
                day: None,
            }),
            to: Some(PartialDate {
                year: 2000,
                month: None,
                day: None,
            }),
        };
        let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(range))));
        let cancel = Cancellation::default();
        let first = engine
            .page(&q, &PageRequest::new(2).unwrap(), cancel)
            .unwrap()
            .unwrap();
        assert_eq!(first.ids, [GameId(0), GameId(4)]);
        assert_eq!(first.exact_total, None);
        let request = PageRequest::new(2)
            .unwrap()
            .after(first.next.unwrap())
            .with_total();
        let second = engine.page(&q, &request, cancel).unwrap().unwrap();
        assert_eq!(second.ids, [GameId(6)]);
        assert_eq!(second.exact_total, Some(3));
        assert!(second.next.is_none());
        let count = engine
            .page(&q, &PageRequest::count_only(), cancel)
            .unwrap()
            .unwrap();
        assert!(count.ids.is_empty());
        assert_eq!(count.exact_total, Some(3));
        let stale = HeaderEngine::new(
            &index,
            &names,
            Snapshot {
                generation: 2,
                ..snapshot
            },
        );
        assert_eq!(
            stale.page(&q, &request, cancel),
            Err(QueryError::StaleCursor)
        );
        assert_eq!(
            engine.page(&Query::new(Expr::True), &request, cancel),
            Err(QueryError::CursorQueryMismatch)
        );
        assert_eq!(
            engine.page(
                &q,
                &PageRequest::new(1).unwrap(),
                Cancellation(Some(&|| true))
            ),
            Err(QueryError::Cancelled)
        );
    }
}
