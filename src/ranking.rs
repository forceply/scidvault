//! Native bounded top-k selection. ChessDB defines keys and cursor semantics;
//! the driver owns allocation and collection. No per-row tree allocation.
use chessdb::query::{
    ExactPosition, Page, PageRequest, Query, QueryError, Result, Snapshot, SortKey,
};
use std::{cmp::Ordering, collections::BinaryHeap};

struct Item<T> {
    key: SortKey,
    value: T,
}
impl<T> PartialEq for Item<T> {
    fn eq(&self, r: &Self) -> bool {
        self.key == r.key
    }
}
impl<T> Eq for Item<T> {}
impl<T> PartialOrd for Item<T> {
    fn partial_cmp(&self, r: &Self) -> Option<Ordering> {
        Some(self.cmp(r))
    }
}
impl<T> Ord for Item<T> {
    fn cmp(&self, r: &Self) -> Ordering {
        self.key.cmp(&r.key)
    }
}
pub(crate) struct Ranked<'a, T> {
    snapshot: Snapshot,
    query: &'a Query,
    request: &'a PageRequest,
    opening: Option<&'a ExactPosition>,
    after: Option<SortKey>,
    heap: BinaryHeap<Item<T>>,
    total: u64,
    more: bool,
    worst: Option<SortKey>,
}
impl<'a, T> Ranked<'a, T> {
    pub fn new(
        snapshot: Snapshot,
        query: &'a Query,
        request: &'a PageRequest,
        opening: Option<&'a ExactPosition>,
    ) -> Result<Self> {
        let after = request.validated_boundary(snapshot, query, opening)?;
        let mut heap = BinaryHeap::new();
        heap.try_reserve_exact(request.limit())
            .map_err(|_| QueryError::ResourceLimit)?;
        Ok(Self {
            snapshot,
            query,
            request,
            opening,
            after,
            heap,
            total: 0,
            more: false,
            worst: None,
        })
    }
    pub fn count(&mut self) -> Result<()> {
        self.total = self.total.checked_add(1).ok_or(QueryError::ResourceLimit)?;
        Ok(())
    }
    #[inline(always)]
    pub fn push(&mut self, key: SortKey, value: T) -> Result<()> {
        if self.request.wants_total() {
            self.count()?;
        }
        let limit = self.request.limit();
        if limit == 0 || self.after.is_some_and(|a| key <= a) {
            return Ok(());
        }
        if let Some(worst) = self.worst {
            self.more = true;
            if key >= worst {
                return Ok(());
            }
            *self.heap.peek_mut().expect("full heap") = Item { key, value };
        } else {
            self.heap.push(Item { key, value });
            if self.heap.len() < limit {
                return Ok(());
            }
        }
        self.worst = self.heap.peek().map(|x| x.key);
        Ok(())
    }
    pub fn finish(self) -> Result<(Page, Vec<T>)> {
        let ordered = self.heap.into_sorted_vec();
        let (keys, values): (Vec<_>, Vec<_>) =
            ordered.into_iter().map(|i| (i.key, i.value)).unzip();
        let page = self.request.finish_ordered(
            self.snapshot,
            self.query,
            self.opening,
            &keys,
            self.more,
            self.request.wants_total().then_some(self.total),
        )?;
        Ok((page, values))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::{
        GameId,
        metadata::{Fact, MetadataView, NumberField, PartialDate},
        query::{Expr, Sort},
    };
    use chessdb_exec::query::PageCollector;
    struct Header(usize);
    impl MetadataView for Header {
        fn text(&self, _: chessdb::metadata::TextField) -> Fact<&str> {
            Fact::Unsupported
        }
        fn number(&self, f: NumberField) -> Fact<u32> {
            let i = self.0;
            match f {
                NumberField::Year => {
                    if i.is_multiple_of(9) {
                        Fact::Missing
                    } else {
                        Fact::Value(1980 + (i % 23) as u32)
                    }
                }
                _ => Fact::Unsupported,
            }
        }
        fn rating(
            &self,
            side: chessdb::metadata::PlayerSide,
            kind: chessdb::metadata::RatingKind,
        ) -> Fact<u32> {
            if kind != chessdb::metadata::RatingKind::ELO {
                return Fact::Unsupported;
            }
            let i = self.0;
            match side {
                chessdb::metadata::PlayerSide::White => {
                    if i.is_multiple_of(11) {
                        Fact::Missing
                    } else {
                        Fact::Value(1800 + (i % 13) as u32 * 40)
                    }
                }
                chessdb::metadata::PlayerSide::Black => {
                    if i.is_multiple_of(7) {
                        Fact::Missing
                    } else {
                        Fact::Value(1900 + (i % 17) as u32 * 20)
                    }
                }
            }
        }
        fn date(&self) -> Fact<PartialDate> {
            if self.0.is_multiple_of(9) {
                Fact::Missing
            } else {
                Fact::Value(PartialDate {
                    year: 1980 + (self.0 % 23) as u16,
                    month: Some(1 + (self.0 % 12) as u8),
                    day: None,
                })
            }
        }
    }
    #[test]
    fn heap_matches_shared_ranked_pages() {
        let snapshot = Snapshot {
            source: [3; 16],
            generation: 7,
        };
        for sort in [
            Sort::YearAscending,
            Sort::YearDescending,
            Sort::WhiteEloDescending,
            Sort::BlackEloDescending,
            Sort::StrongestDescending,
            Sort::DateAscending,
            Sort::DateDescending,
        ] {
            let q = Query::new(Expr::True).with_sort(sort);
            let mut req = PageRequest::new(13).unwrap();
            let mut seen = vec![];
            loop {
                let mut native = Ranked::new(snapshot, &q, &req, None).unwrap();
                let mut reference = PageCollector::new(snapshot, &q, &req).unwrap();
                for i in (0..307).filter(|i| i % 5 != 0) {
                    let header = Header(i);
                    let id = GameId(i as u64);
                    native.push(sort.key(id, &header).unwrap(), id).unwrap();
                    reference.push(id, &header).unwrap();
                }
                let (page, values) = native.finish().unwrap();
                assert_eq!(page, reference.finish().unwrap());
                assert_eq!(page.ids, values);
                seen.extend(page.ids);
                let Some(next) = page.next else {
                    break;
                };
                req = PageRequest::new(13).unwrap().after(next).with_total();
            }
            assert_eq!(seen.len(), 245);
            let mut sorted = seen.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), seen.len());
            let req = PageRequest::count_only();
            let mut c = Ranked::<()>::new(snapshot, &q, &req, None).unwrap();
            for _ in 0..245 {
                c.count().unwrap();
            }
            assert_eq!(c.finish().unwrap().0.exact_total, Some(245));
        }
    }
}
