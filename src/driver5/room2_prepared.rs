//! Isolated P27 diagnostic. No public capability or persistent cache.
//! Retain only checked first-occurrence rows; shared stats and keys are
//! computed on demand from the immutable session, never from replay.
use super::*;
use chessdb::query::{ExactPosition, ExplorerRow, SortKey};

pub(crate) struct Prepared<'s, 'db> {
    session: &'s Session5<'db>,
    selection: Query,
    target: ExactPosition,
    rows: Vec<ExplorerRow>,
}
impl<'db> Session5<'db> {
    pub(crate) fn prepare_explorer_diagnostic<'s>(
        &'s self,
        query: &Query,
        target: &ExactPosition,
        max_row_bytes: usize,
    ) -> Result<Prepared<'s, 'db>> {
        self.prepare_explorer_inner(query, target, max_row_bytes, || {})
    }
    // The injected hook is only used by the deterministic cancellation test.
    // It never changes membership; the ordinary diagnostic uses an empty closure.
    pub(super) fn prepare_explorer_inner<'s>(
        &'s self,
        query: &Query,
        target: &ExactPosition,
        max_row_bytes: usize,
        mut on_match: impl FnMut(),
    ) -> Result<Prepared<'s, 'db>> {
        self.cancel.check()?;
        let selection = query.clone().with_sort(Sort::Id);
        let limit = (max_row_bytes / std::mem::size_of::<ExplorerRow>()).min(self.source.len());
        let mut rows = Vec::new();
        self.visit_opening(&selection, target, 0, |row, _| {
            if rows.len() == limit {
                return Err(Error::ResourceLimit);
            }
            if rows.len() == rows.capacity() {
                let capacity = rows.capacity().saturating_mul(2).max(16).min(limit);
                rows.try_reserve_exact(capacity - rows.len())
                    .map_err(|_| Error::ResourceLimit)?;
                if rows.capacity() > limit {
                    return Err(Error::ResourceLimit);
                }
            }
            rows.push(row);
            on_match();
            self.cancel.check()?;
            Ok(true)
        })?;
        self.cancel.check()?;
        Ok(Prepared {
            session: self,
            selection,
            target: target.clone(),
            rows,
        })
    }
}
impl Prepared<'_, '_> {
    pub(crate) fn retained_row_bytes(&self) -> usize {
        self.rows.capacity() * std::mem::size_of::<ExplorerRow>()
    }
    fn check(&self, query: &Query, target: &ExactPosition) -> Result<()> {
        self.session.cancel.check()?;
        if self.selection != query.clone().with_sort(Sort::Id) || &self.target != target {
            return Err(QueryError::CursorQueryMismatch.into());
        }
        Ok(())
    }
    pub(crate) fn count(&self) -> Result<u64> {
        self.session.cancel.check()?;
        Ok(self.rows.len() as u64)
    }
    pub(crate) fn statistics(&self) -> Result<query::OpeningStatistics> {
        self.session.cancel.check()?;
        let mut continuations =
            std::collections::BTreeMap::<Option<u16>, query::ExplorerStats>::new();
        for row in &self.rows {
            self.session.cancel.check()?;
            continuations
                .entry(row.next)
                .or_default()
                .observe(&self.session.header(row.id)?)?;
        }
        self.session.cancel.check()?;
        Ok(query::OpeningStatistics {
            snapshot: self.session.snapshot,
            selection: self.selection.clone(),
            target: self.target.clone(),
            continuations,
            total: self.rows.len() as u64,
        })
    }
    pub(crate) fn page(
        &self,
        query: &Query,
        target: &ExactPosition,
        request: &PageRequest,
    ) -> Result<query::OpeningRows> {
        self.check(query, target)?;
        crate::opening::Selection::new5(query)?;
        let snapshot = self.session.snapshot;
        let after = request.validated_boundary(snapshot, query, Some(target))?;
        let total = request.wants_total().then_some(self.rows.len() as u64);
        if request.is_count_only() || query.sort() == Sort::Id {
            let start = after.map_or(0, |key| self.rows.partition_point(|row| row.id <= key.id()));
            let end = start.saturating_add(request.limit()).min(self.rows.len());
            let mut rows = Vec::new();
            let mut keys = Vec::new();
            rows.try_reserve_exact(end - start)
                .map_err(|_| Error::ResourceLimit)?;
            keys.try_reserve_exact(end - start)
                .map_err(|_| Error::ResourceLimit)?;
            for row in &self.rows[start..end] {
                self.session.cancel.check()?;
                keys.push(SortKey::by_id(row.id));
                rows.push(row.clone());
            }
            let page = request.finish_ordered(
                snapshot,
                query,
                Some(target),
                &keys,
                !request.is_count_only() && end < self.rows.len(),
                total,
            )?;
            self.session.cancel.check()?;
            return Ok(query::OpeningRows {
                snapshot,
                rows,
                page,
            });
        }
        let mut ranked = crate::ranking::Ranked::new(snapshot, query, request, Some(target))?;
        for row in &self.rows {
            self.session.cancel.check()?;
            ranked.push(
                query.sort().key(row.id, &self.session.header(row.id)?)?,
                row.clone(),
            )?;
        }
        let (page, rows) = ranked.finish()?;
        self.session.cancel.check()?;
        Ok(query::OpeningRows {
            snapshot,
            rows,
            page,
        })
    }
}
