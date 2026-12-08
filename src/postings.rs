//! Session-local CSR acceleration for player/event identity. Inspired by
//! Brett's MIT SCID accelerator, using CBVault's resolved-ID approach and
//! ChessDB folding. Original two-pass dense builder; no HashMap of Vecs,
//! no per-record string materialization or persistent sidecar trust.
use crate::codec::{Index, Names};
use chessdb::{
    query::{Cancellation, QueryError, Result},
    text::{Needle, TextMatch, fold_into},
};
struct Csr {
    starts: Vec<u32>,
    ids: Vec<u32>,
}
fn zeroes(n: usize) -> Result<Vec<u32>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)
        .map_err(|_| QueryError::ResourceLimit)?;
    v.resize(n, 0);
    Ok(v)
}
fn increment(counts: &mut [u32], id: u32) -> Result<()> {
    let c = counts
        .get_mut(id as usize)
        .ok_or(QueryError::Undecodable("SCID name id"))?;
    *c = c.checked_add(1).ok_or(QueryError::ResourceLimit)?;
    Ok(())
}
impl Csr {
    fn new(counts: &[u32]) -> Result<Self> {
        let mut starts = zeroes(counts.len() + 1)?;
        for (i, &count) in counts.iter().enumerate() {
            starts[i + 1] = starts[i]
                .checked_add(count)
                .ok_or(QueryError::ResourceLimit)?;
        }
        let ids = zeroes(*starts.last().unwrap() as usize)?;
        Ok(Self { starts, ids })
    }
    fn fill(&mut self, cursors: &mut [u32], entity: u32, id: u32) -> Result<()> {
        let i = entity as usize;
        let p = cursors
            .get_mut(i)
            .ok_or(QueryError::Undecodable("SCID name id"))?;
        let slot = self.starts[i]
            .checked_add(*p)
            .ok_or(QueryError::ResourceLimit)?;
        if slot >= self.starts[i + 1] {
            return Err(QueryError::Backend("CSR count"));
        }
        self.ids[slot as usize] = id;
        *p += 1;
        Ok(())
    }
    fn get(&self, id: u32) -> &[u32] {
        let i = id as usize;
        if i >= self.starts.len() - 1 {
            return &[];
        }
        &self.ids[self.starts[i] as usize..self.starts[i + 1] as usize]
    }
    fn bytes(&self) -> usize {
        4 * (self.starts.capacity() + self.ids.capacity())
    }
}
pub(crate) struct Postings {
    player: Csr,
    event: Csr,
}
impl Postings {
    pub fn build(
        index: &Index<'_>,
        names: &Names,
        max_bytes: usize,
        cancel: Cancellation<'_>,
    ) -> Result<Self> {
        // Upper bound on live payload incl. two cursor/count arrays.
        let entities = names
            .count(0)
            .checked_add(names.count(1))
            .ok_or(QueryError::ResourceLimit)?;
        let bytes = entities
            .checked_mul(8)
            .and_then(|n| n.checked_add(8))
            .and_then(|n| index.len().checked_mul(12).and_then(|m| n.checked_add(m)))
            .ok_or(QueryError::ResourceLimit)?;
        if bytes > max_bytes {
            return Err(QueryError::ResourceLimit);
        }
        let mut player = zeroes(names.count(0))?;
        let mut event = zeroes(names.count(1))?;
        for id in 0..index.len() {
            cancel.check()?;
            let h = index
                .view(id)
                .ok_or(QueryError::Undecodable("SCID header"))?;
            if h.flags() & 8 != 0 {
                continue;
            }
            let [w, b, e, _, _] = h.name_ids();
            increment(&mut player, w)?;
            if w != b {
                increment(&mut player, b)?;
            }
            increment(&mut event, e)?;
        }
        let mut p = Csr::new(&player)?;
        let mut e = Csr::new(&event)?;
        player.fill(0);
        event.fill(0);
        for id in 0..index.len() {
            cancel.check()?;
            let h = index
                .view(id)
                .ok_or(QueryError::Undecodable("SCID header"))?;
            if h.flags() & 8 != 0 {
                continue;
            }
            let [w, b, ev, _, _] = h.name_ids();
            let id = u32::try_from(id).map_err(|_| QueryError::ResourceLimit)?;
            p.fill(&mut player, w, id)?;
            if w != b {
                p.fill(&mut player, b, id)?;
            }
            e.fill(&mut event, ev, id)?;
        }
        Ok(Self {
            player: p,
            event: e,
        })
    }
    pub fn player(&self, id: u32) -> &[u32] {
        self.player.get(id)
    }
    pub fn event(&self, id: u32) -> &[u32] {
        self.event.get(id)
    }
    pub fn bytes(&self) -> usize {
        self.player.bytes() + self.event.bytes()
    }
}
/// Compact folded-name dictionary. Exact search is a binary range lookup,
/// not a per-query fold of every native name. The keys borrow one UTF-8
/// arena; ambiguous folds are returned as such, never collapsed to one ID.
#[derive(Clone, Copy)]
struct FoldedKey {
    offset: u32,
    len: u32,
    id: u32,
}
pub(crate) struct FoldedNames {
    arena: String,
    keys: Vec<FoldedKey>,
}
impl FoldedNames {
    pub fn build(
        names: &Names,
        kind: usize,
        max_bytes: usize,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Self>> {
        let count = names.count(kind);
        let key_bytes = count
            .checked_mul(std::mem::size_of::<FoldedKey>())
            .ok_or(QueryError::ResourceLimit)?;
        if key_bytes > max_bytes {
            return Err(QueryError::ResourceLimit);
        }
        let arena_limit = max_bytes - key_bytes;
        let mut keys = Vec::new();
        keys.try_reserve_exact(count)
            .map_err(|_| QueryError::ResourceLimit)?;
        let mut arena = String::new();
        let mut scratch = String::new();
        for id in 0..count {
            cancel.check()?;
            let Some(raw) = names.get(kind, id as u32) else {
                return Ok(None);
            };
            if matches!(raw, b"" | b"?") {
                continue;
            }
            let Some(text) = names.decode_name(kind, id as u32, raw) else {
                return Ok(None);
            };
            scratch.clear();
            fold_into(text, &mut scratch);
            let next = arena
                .len()
                .checked_add(scratch.len())
                .ok_or(QueryError::ResourceLimit)?;
            if next > arena_limit || next > u32::MAX as usize {
                return Err(QueryError::ResourceLimit);
            }
            if next > arena.capacity() {
                let cap = next
                    .max(arena.capacity().saturating_mul(2))
                    .min(arena_limit);
                arena
                    .try_reserve_exact(cap - arena.len())
                    .map_err(|_| QueryError::ResourceLimit)?;
            }
            keys.push(FoldedKey {
                offset: arena.len() as u32,
                len: scratch.len() as u32,
                id: id as u32,
            });
            arena.push_str(&scratch);
        }
        keys.sort_unstable_by(|a, b| {
            let text = |k: &FoldedKey| &arena[k.offset as usize..(k.offset + k.len) as usize];
            text(a).cmp(text(b)).then(a.id.cmp(&b.id))
        });
        cancel.check()?;
        Ok(Some(Self { arena, keys }))
    }
    pub fn bytes(&self) -> usize {
        self.arena.capacity() + self.keys.capacity() * std::mem::size_of::<FoldedKey>()
    }
    fn key(&self, k: &FoldedKey) -> &str {
        &self.arena[k.offset as usize..(k.offset + k.len) as usize]
    }
    /// None denotes more than one matching native identity. Some(None)
    /// denotes no match. Caller must use the complete fallback for ambiguity.
    pub fn exact_unique(&self, value: &str) -> Result<Option<Option<u32>>> {
        let mut folded = String::new();
        fold_into(value.trim(), &mut folded);
        if folded.is_empty() {
            return Err(QueryError::Invalid("blank name"));
        }
        let start = self.keys.partition_point(|k| self.key(k) < folded.as_str());
        let Some(k) = self.keys.get(start).filter(|k| self.key(k) == folded) else {
            return Ok(Some(None));
        };
        if self
            .keys
            .get(start + 1)
            .is_some_and(|next| self.key(next) == folded)
        {
            return Ok(None);
        }
        Ok(Some(Some(k.id)))
    }
}
/// Resolve with the shared text semantics, not Brett's lowercase-only
/// lookup. Return None on undecodable names: the caller must use shared
/// evaluation to preserve per-record error/Boolean short circuit semantics.
pub(crate) fn resolve(
    names: &Names,
    kind: usize,
    value: &str,
    mode: TextMatch,
) -> Result<Option<Vec<u32>>> {
    resolve_cancelable(names, kind, value, mode, Cancellation::default())
}
pub(crate) fn resolve_cancelable(
    names: &Names,
    kind: usize,
    value: &str,
    mode: TextMatch,
    cancel: Cancellation<'_>,
) -> Result<Option<Vec<u32>>> {
    cancel.check()?;
    let needle = Needle::new(value, mode).ok_or(QueryError::Invalid("blank name"))?;
    let mut out = Vec::new();
    let mut scratch = String::new();
    for id in 0..names.count(kind) {
        if id & 63 == 0 {
            cancel.check()?;
        }
        let Some(bytes) = names.get(kind, id as u32) else {
            return Ok(None);
        };
        if matches!(bytes, b"" | b"?") {
            continue;
        }
        let Some(text) = names.decode_name(kind, id as u32, bytes) else {
            return Ok(None);
        };
        scratch.clear();
        fold_into(text, &mut scratch);
        if needle.matches_folded(&scratch) {
            out.try_reserve(1).map_err(|_| QueryError::ResourceLimit)?;
            out.push(id as u32);
        }
    }
    Ok(Some(out))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dense_csr_deduplicates_and_bounds() {
        let mut c = Csr::new(&[2, 0, 1]).unwrap();
        let mut cursor = [0; 3];
        c.fill(&mut cursor, 0, 2).unwrap();
        c.fill(&mut cursor, 0, 5).unwrap();
        c.fill(&mut cursor, 2, 7).unwrap();
        assert_eq!(c.get(0), [2, 5]);
        assert!(c.get(1).is_empty());
        assert_eq!(c.get(2), [7]);
        assert!(c.get(3).is_empty());
        assert!(c.fill(&mut cursor, 2, 9).is_err());
    }
    #[test]
    fn actual_index_names_and_active_identity_semantics() {
        // Native namebase with two players and one event/site/round.
        let mut raw = vec![0u8; 36];
        raw[..8].copy_from_slice(b"Scid.sn\0");
        raw[14] = 2;
        raw[17] = 1;
        raw[20] = 1;
        raw[23] = 1;
        raw.extend_from_slice(&[0, 0, 1, 5]);
        raw.extend_from_slice(b"Alpha");
        raw.extend_from_slice(&[0, 1, 1, 4, 0]);
        raw.extend_from_slice(b"Beta");
        for name in [b"Event".as_slice(), b"Site", b"Round"] {
            raw.extend_from_slice(&[0, 0, 1, name.len() as u8]);
            raw.extend_from_slice(name);
        }
        let names = Names::parse(&raw).unwrap();
        let mut idx = vec![0u8; 182];
        idx[..8].copy_from_slice(b"Scid.si\0");
        idx[8..10].copy_from_slice(&400u16.to_be_bytes());
        idx[16] = 4;
        for (white, black, deleted) in [
            (0u8, 0u8, false),
            (0, 1, false),
            (1, 0, true),
            (1, 1, false),
        ] {
            let mut row = [0u8; 47];
            row[11] = white;
            row[13] = black;
            row[8] = if deleted { 8 } else { 0 };
            idx.extend_from_slice(&row);
        }
        let index = Index::parse(&idx).unwrap();
        let folded = FoldedNames::build(&names, 0, 1024, Cancellation::default())
            .unwrap()
            .unwrap();
        assert_eq!(folded.exact_unique(" ÁLPHA ").unwrap(), Some(Some(0)));
        assert_eq!(folded.exact_unique("absent").unwrap(), Some(None));
        assert!(matches!(
            FoldedNames::build(&names, 0, 1, Cancellation::default()),
            Err(QueryError::ResourceLimit)
        ));
        let p = Postings::build(&index, &names, 1024, Cancellation::default()).unwrap();
        assert_eq!(p.player(0), [0, 1]);
        assert_eq!(p.player(1), [1, 3]);
        assert_eq!(p.event(0), [0, 1, 3]);
        assert_eq!(
            resolve(&names, 0, "ALPHA", TextMatch::Exact).unwrap(),
            Some(vec![0])
        );
        assert!(matches!(
            Postings::build(&index, &names, 1, Cancellation::default()),
            Err(QueryError::ResourceLimit)
        ));
        let mut bad = idx.clone();
        bad[182 + 11] = 3;
        assert!(matches!(
            Postings::build(
                &Index::parse(&bad).unwrap(),
                &names,
                1024,
                Cancellation::default()
            ),
            Err(QueryError::Undecodable(_))
        ));
    }
}
