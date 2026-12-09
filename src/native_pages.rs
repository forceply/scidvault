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
/// Borrowed, exact active-record candidate set, only after the shared
/// predicate has been validated and native name resolution is unambiguous.
pub(crate) enum Candidates<'a> {
    Single(&'a [u32]),
    Both(&'a [u32], &'a [u32]),
}
impl<'a> Candidates<'a> {
    pub fn from(self, start: usize) -> CandidateCursor<'a> {
        let skip = |list: &'a [u32]| &list[list.partition_point(|&id| (id as usize) < start)..];
        match self {
            Self::Single(a) => CandidateCursor {
                a: skip(a),
                b: None,
                skewed: false,
            },
            Self::Both(a, b) => {
                let (mut a, mut b) = (skip(a), skip(b));
                if a.len() > b.len() {
                    std::mem::swap(&mut a, &mut b);
                }
                CandidateCursor {
                    a,
                    b: Some(b),
                    skewed: b.len() > a.len().saturating_mul(8),
                }
            }
        }
    }
}
pub(crate) struct CandidateCursor<'a> {
    a: &'a [u32],
    b: Option<&'a [u32]>,
    skewed: bool,
}
impl CandidateCursor<'_> {
    pub fn next(&mut self, cancel: Cancellation<'_>) -> Result<Option<u32>> {
        if self.b.is_none() {
            cancel.check()?;
            return Ok(self.a.split_first().map(|(&id, rest)| {
                self.a = rest;
                id
            }));
        }
        let b = self.b.as_mut().unwrap();
        while let Some((&id, rest)) = self.a.split_first() {
            self.a = rest;
            cancel.check()?;
            if self.skewed {
                *b = &b[b.partition_point(|&other| other < id)..];
            } else {
                let mut skipped = 0;
                while b.first().is_some_and(|&other| other < id) {
                    *b = &b[1..];
                    skipped += 1;
                    if skipped & 63 == 0 {
                        cancel.check()?;
                    }
                }
            }
            let Some(&other) = b.first() else {
                self.a = &[];
                break;
            };
            if other == id {
                return Ok(Some(id));
            }
        }
        cancel.check()?;
        Ok(None)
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
        // Unprepared single-event exact count: fold the bounded name table
        // once instead of repeatedly folding the same strings per record.
        // Ambiguous/undecodable dictionaries and invalid row IDs fall back
        // to canonical evaluation, including its record-order errors.
        if accelerator.is_none()
            && request.is_count_only()
            && let Some((TextField::Event, value, TextMatch::Exact)) = text_atom(query.expression())
            && self.names.count(1) <= self.index.len() / 8
            && let Some(ids) =
                postings::resolve_cancelable(self.names, 1, value, TextMatch::Exact, cancel)?
            && ids.len() <= 1
        {
            let count = self.names.count(1);
            let mut total = 0u64;
            let target = ids.first().copied();
            let mut valid = true;
            for i in 0..self.index.len() {
                cancel.check()?;
                let h = self
                    .index
                    .view(i)
                    .ok_or(QueryError::Undecodable("SCID header"))?;
                if h.flags() & 8 != 0 {
                    continue;
                }
                let id = h.event_id();
                if id as usize >= count {
                    valid = false;
                    break;
                }
                total += u64::from(target == Some(id));
            }
            if valid {
                cancel.check()?;
                return request
                    .finish_ordered(self.snapshot, query, None, &[], false, Some(total))
                    .map(Some);
            }
        }
        let Some(candidates) = self.candidates(query, accelerator, cancel)? else {
            return Ok(None);
        };
        let list = match candidates {
            Candidates::Single(list) => list,
            Candidates::Both(a, b) => {
                return self
                    .intersection_page(query, request, cancel, after, a, b)
                    .map(Some);
            }
        };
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
    /// Caller has performed shared capability/projection preflight.
    /// Sort does not affect the candidate set; ranked consumers must still
    /// apply the shared sorting/cursor contract to the selected records.
    pub fn candidates<'a>(
        &self,
        query: &Query,
        accelerator: Option<&'a Accelerator>,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Candidates<'a>>> {
        cancel.check()?;
        let Some(accelerator) = accelerator else {
            return Ok(None);
        };
        if let Expr::All(clauses) = query.expression()
            && clauses.len() == 2
            && let (Some(a), Some(b)) = (name_shape(&clauses[0]), name_shape(&clauses[1]))
        {
            let Some(a) = self.resolve_list(accelerator, a, cancel)? else {
                return Ok(None);
            };
            let Some(b) = self.resolve_list(accelerator, b, cancel)? else {
                return Ok(None);
            };
            return Ok(Some(Candidates::Both(a, b)));
        }
        let Some(shape) = name_shape(query.expression()) else {
            return Ok(None);
        };
        Ok(self
            .resolve_list(accelerator, shape, cancel)?
            .map(Candidates::Single))
    }
    fn resolve_list<'a>(
        &self,
        accelerator: &'a Accelerator,
        shape: (usize, &str, TextMatch),
        cancel: Cancellation<'_>,
    ) -> Result<Option<&'a [u32]>> {
        let (kind, value, mode) = shape;
        let Accelerator { postings, folded } = accelerator;
        let unique = if mode == TextMatch::Exact
            && let Some(folded) = &folded[kind]
        {
            let Some(id) = folded.exact_unique(value)? else {
                return Ok(None);
            };
            id
        } else {
            let Some(ids) = postings::resolve_cancelable(self.names, kind, value, mode, cancel)?
            else {
                return Ok(None);
            };
            if ids.len() > 1 {
                return Ok(None);
            }
            ids.first().copied()
        };
        Ok(Some(unique.map_or(&[][..], |id| {
            if kind == 0 {
                postings.player(id)
            } else {
                postings.event(id)
            }
        })))
    }
    fn intersection_page<'a>(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
        after: Option<u64>,
        a: &'a [u32],
        b: &'a [u32],
    ) -> Result<Page> {
        let start = if request.wants_total() {
            0
        } else {
            after.map_or(0, |id| {
                usize::try_from(id.saturating_add(1)).unwrap_or(usize::MAX)
            })
        };
        let mut candidates = Candidates::Both(a, b).from(start);
        let mut keys = Vec::new();
        keys.try_reserve_exact(request.limit().min(a.len()).min(b.len()))
            .map_err(|_| QueryError::ResourceLimit)?;
        let mut total = 0u64;
        let mut more = false;
        while let Some(id) = candidates.next(cancel)? {
            if request.wants_total() {
                total += 1;
            }
            if request.is_count_only() || after.is_some_and(|v| u64::from(id) <= v) {
                continue;
            }
            if keys.len() == request.limit() {
                more = true;
                if !request.wants_total() {
                    break;
                }
            } else {
                let h = self
                    .index
                    .view(id as usize)
                    .ok_or(QueryError::Undecodable("SCID posting"))?;
                keys.push(Sort::Id.key(GameId(u64::from(id)), &HeaderView::new(h, self.names))?);
            }
        }
        cancel.check()?;
        request.finish_ordered(
            self.snapshot,
            query,
            None,
            &keys,
            more,
            request.wants_total().then_some(total),
        )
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

#[cfg(test)]
mod intersection_tests {
    use super::*;
    #[test]
    fn intersections_match_complete_reference_pages_and_totals() {
        use chessdb_exec::query::PageCollector;
        let mut raw = vec![0u8; 36];
        raw[..8].copy_from_slice(b"Scid.sn\0");
        raw[14] = 3;
        raw[17] = 2;
        raw[20] = 1;
        raw[23] = 1;
        for table in [
            vec!["Alpha", "Beta", "?"],
            vec!["Event", "Other"],
            vec!["Site"],
            vec!["Round"],
        ] {
            for (i, name) in table.into_iter().enumerate() {
                raw.extend_from_slice(&[0, i as u8, 1, name.len() as u8]);
                if i > 0 {
                    raw.push(0);
                }
                raw.extend_from_slice(name.as_bytes());
            }
        }
        let names = Names::parse(&raw).unwrap();
        let mut raw = vec![0u8; 182];
        raw[..8].copy_from_slice(b"Scid.si\0");
        raw[8..10].copy_from_slice(&400u16.to_be_bytes());
        raw[14..17].copy_from_slice(&[0, 1, 0]);
        for i in 0..256usize {
            let mut row = [0u8; 47];
            row[11] = (i % 3) as u8;
            row[13] = (i / 3 % 3) as u8;
            row[16] = (i / 9 % 2) as u8;
            if i % 7 == 0 {
                row[8] = 8;
            }
            raw.extend(row);
        }
        let index = Index::parse(&raw).unwrap();
        let snapshot = Snapshot {
            source: [7; 16],
            generation: 0,
        };
        let mut engine = HeaderEngine::new(&index, &names, snapshot);
        let cancel = Cancellation::default();
        for value in ["Event", "EVENT", "Other", "absent", "?"] {
            let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                field: TextField::Event,
                value: value.into(),
                mode: TextMatch::Exact,
            })));
            let plan = search::compile_reference(&q).unwrap();
            let mut executor = search::Executor::shared(&plan);
            let mut count = 0u64;
            for i in 0..index.len() {
                count += u64::from(
                    executor
                        .matches(
                            GameId(i as u64),
                            index.view(i).unwrap(),
                            &names,
                            || panic!("metadata only"),
                            cancel,
                        )
                        .unwrap(),
                );
            }
            assert_eq!(
                engine
                    .page(&q, &PageRequest::count_only(), cancel)
                    .unwrap()
                    .unwrap()
                    .exact_total,
                Some(count)
            );
            let mut bad = raw.clone();
            bad[182 + 47 + 16] = 255; // invalid active event ID
            let bad_index = Index::parse(&bad).unwrap();
            let bad_engine = HeaderEngine::new(&bad_index, &names, snapshot);
            assert!(
                bad_engine
                    .page(&q, &PageRequest::count_only(), cancel)
                    .unwrap()
                    .is_none()
            );
        }
        engine.build_postings(1 << 20, cancel).unwrap();
        let text = |field, value: &str| {
            Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                field,
                value: value.into(),
                mode: TextMatch::Exact,
            }))
        };
        let player = |value: &str| text(TextField::White, value).or(text(TextField::Black, value));
        for expr in [
            player("Alpha").and(player("Beta")),
            player("Alpha").and(player("Alpha")),
            player("Alpha").and(player("absent")),
            player("Alpha").and(text(TextField::Event, "Event")),
            text(TextField::Event, "Other").and(player("Beta")),
            text(TextField::Event, "Other").and(text(TextField::Event, "Event")),
        ] {
            let q = Query::new(expr);
            let plan = search::compile_reference(&q).unwrap();
            let mut executor = search::Executor::shared(&plan);
            let reference = |request: &PageRequest, executor: &mut search::Executor<'_>| {
                let mut c = PageCollector::new(snapshot, &q, request).unwrap();
                for i in c.ordered_resume_after().map_or(0, |id| id.0 as usize + 1)..index.len() {
                    let h = index.view(i).unwrap();
                    if executor
                        .matches(
                            GameId(i as u64),
                            h,
                            &names,
                            || panic!("metadata only"),
                            cancel,
                        )
                        .unwrap()
                    {
                        c.push(GameId(i as u64), &HeaderView::new(h, &names))
                            .unwrap();
                    }
                    if c.ordered_id_complete() {
                        break;
                    }
                }
                c.finish().unwrap()
            };
            let mut request = PageRequest::new(7).unwrap();
            let mut seen = 0;
            loop {
                let got = engine.page(&q, &request, cancel).unwrap().unwrap();
                assert_eq!(got, reference(&request, &mut executor));
                seen += got.ids.len();
                match got.next {
                    Some(next) => request = PageRequest::new(7).unwrap().after(next).with_total(),
                    None => break,
                }
            }
            let count = engine
                .page(&q, &PageRequest::count_only(), cancel)
                .unwrap()
                .unwrap();
            assert_eq!(count.exact_total, Some(seen as u64));
            assert_eq!(count, reference(&PageRequest::count_only(), &mut executor));
        }
    }
}
