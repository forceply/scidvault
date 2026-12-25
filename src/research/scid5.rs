// SPDX-License-Identifier: MIT
//! Isolated physical-format research; NOT a supported driver.
//! Layout facts from Fulvio Benini's MIT codec_scid5.h, pinned in provenance.
//! No SCID executable or C++ dependency. No logical projection or variant claim.
use std::ops::Range;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Error {
    Index,
    Name,
    Range,
    Limit,
    Cancelled,
}
type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Row {
    pub ids: [u32; 5],
    pub counts: [u8; 3], // comment, variation, NAG
    pub chess960: bool,
    pub dates: [u32; 2],
    pub ratings: [u16; 2],
    pub rating_types: [u8; 2],
    pub flags: u32,
    pub plies: u16,
    pub offset: u64,
    pub length: u32,
    pub stored_line: u8,
    pub material: u32,
    pub home_count: u8,
    pub home: [u8; 8],
    pub result: u8,
    pub eco: u16,
}
/// Borrowed selective access: no owned header or decoding of unrelated words.
#[derive(Clone, Copy)]
pub(crate) struct RowView<'a>(&'a [u8; 56]);
impl<'a> RowView<'a> {
    pub fn bytes(self) -> &'a [u8; 56] {
        self.0
    }
    fn word(self, i: usize) -> u32 {
        u32::from_le_bytes(self.0[i * 4..i * 4 + 4].try_into().unwrap())
    }
    pub fn ids(self) -> [u32; 5] {
        [
            self.word(0) & 0xfffffff,
            self.word(1) & 0xfffffff,
            self.word(2) & 0xfffffff,
            self.word(3),
            self.word(4) & 0x7fffffff,
        ]
    }
    pub fn chess960(self) -> bool {
        self.word(4) >> 31 != 0
    }
    pub fn flags(self) -> u32 {
        self.word(7) & 0x3fffff
    }
    pub fn location(self) -> (u64, u32) {
        let high = self.word(8);
        (
            (u64::from(high & 0x7fff) << 32) | u64::from(self.word(9)),
            high >> 15,
        )
    }
    /// Selective checked location; no unrelated metadata unpacking.
    pub fn body_range(self, size: u64) -> Result<Range<u64>> {
        let (offset, length) = self.location();
        checked_body_range(offset, length, size)
    }
    pub fn dates(self) -> [u32; 2] {
        [self.packed_date::<false>(), self.packed_date::<true>()]
    }
    #[inline]
    pub fn packed_date<const EVENT: bool>(self) -> u32 {
        self.word(if EVENT { 6 } else { 5 }) & 0xfffff
    }
    pub fn counts(self) -> [u8; 3] {
        [
            (self.word(0) >> 28) as u8,
            (self.word(1) >> 28) as u8,
            (self.word(2) >> 28) as u8,
        ]
    }
    pub fn ratings(self) -> [u16; 2] {
        [(self.word(5) >> 20) as u16, (self.word(6) >> 20) as u16]
    }
    pub fn rating_types(self) -> [u8; 2] {
        let word = self.word(11);
        [((word >> 21) & 7) as u8, ((word >> 18) & 7) as u8]
    }
    pub fn reported_plies(self) -> u16 {
        (self.word(7) >> 22) as u16
    }
    pub fn material(self) -> u32 {
        self.word(10) & 0xffffff
    }
    pub fn stored_line(self) -> u8 {
        (self.word(10) >> 24) as u8
    }
    pub fn home_pawn_data(self) -> [u8; 9] {
        let mut result = [0u8; 9];
        result[0] = (self.word(11) >> 24) as u8;
        result[1..].copy_from_slice(&self.0[48..]);
        result
    }
    pub fn score(self) -> u8 {
        ((self.word(11) >> 16) & 3) as u8
    }
    pub fn eco(self) -> u16 {
        self.word(11) as u16
    }
    /// All 32 physical scalar fields, in the independent oracle order.
    /// No chess legality or logical-header interpretation in this view.
    pub fn scalar_fields(self) -> [u64; 32] {
        let [white, black, event, site, round] = self.ids();
        let [comments, variations, nags] = self.counts();
        let [date, event_date] = self.dates();
        let [white_rating, black_rating] = self.ratings();
        let [white_type, black_type] = self.rating_types();
        let (offset, length) = self.location();
        let home = self.home_pawn_data();
        [
            white.into(),
            black.into(),
            event.into(),
            site.into(),
            round.into(),
            comments.into(),
            variations.into(),
            nags.into(),
            self.chess960().into(),
            date.into(),
            event_date.into(),
            white_rating.into(),
            black_rating.into(),
            white_type.into(),
            black_type.into(),
            self.flags().into(),
            self.reported_plies().into(),
            offset,
            length.into(),
            self.stored_line().into(),
            self.material().into(),
            self.score().into(),
            self.eco().into(),
            home[0].into(),
            home[1].into(),
            home[2].into(),
            home[3].into(),
            home[4].into(),
            home[5].into(),
            home[6].into(),
            home[7].into(),
            home[8].into(),
        ]
    }
    pub fn decode(self) -> Row {
        Row::decode(self.0)
    }
}

pub(crate) struct Index<'a>(&'a [u8]);
impl<'a> Index<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        if !bytes.len().is_multiple_of(56) {
            return Err(Error::Index);
        }
        if bytes.len() / 56 >= u32::MAX as usize {
            return Err(Error::Limit);
        }
        Ok(Self(bytes))
    }
    pub fn len(&self) -> usize {
        self.0.len() / 56
    }
    pub fn row(&self, id: usize) -> Option<Row> {
        self.view(id).map(RowView::decode)
    }
    pub fn view(&self, id: usize) -> Option<RowView<'a>> {
        let p = id.checked_mul(56)?;
        Some(RowView(self.0.get(p..p.checked_add(56)?)?.try_into().ok()?))
    }
}
impl Row {
    pub fn decode(b: &[u8; 56]) -> Self {
        let w = |i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
        let a = w(0);
        let k = w(1);
        let e = w(2);
        let r = w(4);
        let d = w(5);
        let ed = w(6);
        let f = w(7);
        let l = w(8);
        let m = w(10);
        let h = w(11);
        Self {
            ids: [
                a & 0xfffffff,
                k & 0xfffffff,
                e & 0xfffffff,
                w(3),
                r & 0x7fffffff,
            ],
            counts: [(a >> 28) as u8, (k >> 28) as u8, (e >> 28) as u8],
            chess960: r >> 31 != 0,
            dates: [d & 0xfffff, ed & 0xfffff],
            ratings: [(d >> 20) as u16, (ed >> 20) as u16],
            rating_types: [((h >> 21) & 7) as u8, ((h >> 18) & 7) as u8],
            flags: f & 0x3fffff,
            plies: (f >> 22) as u16,
            offset: (u64::from(l & 0x7fff) << 32) | u64::from(w(9)),
            length: l >> 15,
            stored_line: (m >> 24) as u8,
            material: m & 0xffffff,
            home_count: (h >> 24) as u8,
            home: b[48..].try_into().unwrap(),
            result: ((h >> 16) & 3) as u8,
            eco: h as u16,
        }
    }
    pub fn encode(self) -> Result<[u8; 56]> {
        if self.ids[..3].iter().any(|&n| n >= 1 << 28)
            || self.ids[4] >= 1 << 31
            || self.counts.iter().any(|&n| n > 15)
            || self.dates.iter().any(|&n| n >= 1 << 20)
            || self.ratings.iter().any(|&n| n >= 1 << 12)
            || self.rating_types.iter().any(|&n| n > 7)
            || self.flags >= 1 << 22
            || self.plies >= 1024
            || self.offset >= 1 << 47
            || self.length >= 1 << 17
            || self.material >= 1 << 24
            || self.result > 3
        {
            return Err(Error::Limit);
        }
        let w = [
            u32::from(self.counts[0]) << 28 | self.ids[0],
            u32::from(self.counts[1]) << 28 | self.ids[1],
            u32::from(self.counts[2]) << 28 | self.ids[2],
            self.ids[3],
            u32::from(self.chess960) << 31 | self.ids[4],
            u32::from(self.ratings[0]) << 20 | self.dates[0],
            u32::from(self.ratings[1]) << 20 | self.dates[1],
            u32::from(self.plies) << 22 | self.flags,
            self.length << 15 | (self.offset >> 32) as u32,
            self.offset as u32,
            u32::from(self.stored_line) << 24 | self.material,
            u32::from(self.home_count) << 24
                | u32::from(self.rating_types[0]) << 21
                | u32::from(self.rating_types[1]) << 18
                | u32::from(self.result) << 16
                | u32::from(self.eco),
        ];
        let mut out = [0; 56];
        for (dst, word) in out[..48].chunks_exact_mut(4).zip(w) {
            dst.copy_from_slice(&word.to_le_bytes());
        }
        out[48..].copy_from_slice(&self.home);
        Ok(out)
    }
    pub fn body_range(self, size: u64) -> Result<Range<u64>> {
        checked_body_range(self.offset, self.length, size)
    }
}
fn checked_body_range(offset: u64, length: u32, size: u64) -> Result<Range<u64>> {
    let end = offset.checked_add(u64::from(length)).ok_or(Error::Range)?;
    if offset >= 1 << 47
        || length == 0
        || length >= 1 << 17
        || end > size
        || offset / 131072 != (end - 1) / 131072
    {
        return Err(Error::Range);
    }
    Ok(offset..end)
}
/// Borrow the original payload; no per-name text copying, no guessing encoding.
/// Retain unknown database-info items and their ordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InfoKey {
    Type,
    Description,
    Autoload,
    Flag1,
    Flag2,
    Flag3,
    Flag4,
    Flag5,
    Flag6,
}
impl InfoKey {
    pub(crate) const ALL: [Self; 9] = [
        Self::Type,
        Self::Description,
        Self::Autoload,
        Self::Flag1,
        Self::Flag2,
        Self::Flag3,
        Self::Flag4,
        Self::Flag5,
        Self::Flag6,
    ];
    pub(crate) fn prefix(self) -> &'static [u8] {
        match self {
            Self::Type => b"type",
            Self::Description => b"description",
            Self::Autoload => b"autoload",
            Self::Flag1 => b"flag1",
            Self::Flag2 => b"flag2",
            Self::Flag3 => b"flag3",
            Self::Flag4 => b"flag4",
            Self::Flag5 => b"flag5",
            Self::Flag6 => b"flag6",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InfoEntry<'a> {
    pub raw: &'a [u8],
    pub recognized: Option<(InfoKey, &'a [u8])>,
}
impl<'a> InfoEntry<'a> {
    fn decode(raw: &'a [u8]) -> Self {
        let recognized = InfoKey::ALL
            .into_iter()
            .find_map(|key| raw.strip_prefix(key.prefix()).map(|value| (key, value)));
        Self { raw, recognized }
    }
}

/// Compact directory for admitted namebases up to 4 GiB. Larger sources
/// keep full-width offsets; no truncation or hidden physical format limit.
trait Span: Clone {
    fn from_range(range: Range<usize>) -> Self;
    fn range(&self) -> Range<usize>;
}
impl Span for Range<u32> {
    #[inline]
    fn from_range(range: Range<usize>) -> Self {
        debug_assert!(range.end <= u32::MAX as usize);
        range.start as u32..range.end as u32
    }
    #[inline]
    fn range(&self) -> Range<usize> {
        self.start as usize..self.end as usize
    }
}
impl Span for Range<usize> {
    #[inline]
    fn from_range(range: Range<usize>) -> Self {
        range
    }
    #[inline]
    fn range(&self) -> Range<usize> {
        self.clone()
    }
}
#[derive(Clone)]
struct Directory<S> {
    names: [Vec<S>; 4],
    info: Vec<S>,
}
#[derive(Clone)]
enum NameDirectory {
    Compact(Directory<Range<u32>>),
    Wide(Directory<Range<usize>>),
}
pub(crate) struct Names<'a> {
    bytes: &'a [u8],
    directory: std::borrow::Cow<'a, NameDirectory>,
}
/// Own raw bytes and their admitted directory without a self-referential
/// structure. Read sessions borrow the already parsed directory.
pub(crate) struct OwnedNames {
    bytes: Vec<u8>,
    directory: NameDirectory,
}
impl OwnedNames {
    pub fn parse(
        bytes: Vec<u8>,
        max_spans: usize,
        max_span_bytes: usize,
        stop: Option<&dyn Fn() -> bool>,
    ) -> Result<Self> {
        let directory = Names::parse_cancelable(&bytes, max_spans, max_span_bytes, stop)?
            .directory
            .into_owned();
        Ok(Self { bytes, directory })
    }
    pub fn view(&self) -> Names<'_> {
        Names {
            bytes: &self.bytes,
            directory: std::borrow::Cow::Borrowed(&self.directory),
        }
    }
}
#[inline]
fn varint(bytes: &[u8], pos: &mut usize) -> Result<u64> {
    // Most name entries fit one or two bytes. Handle these directly while
    // preserving the existing checked 64-bit fallback and malformed policy.
    let first = *bytes.get(*pos).ok_or(Error::Name)?;
    *pos += 1;
    if first < 128 {
        return Ok(u64::from(first));
    }
    let second = *bytes.get(*pos).ok_or(Error::Name)?;
    *pos += 1;
    let mut n = u64::from(first & 127) | (u64::from(second & 127) << 7);
    if second < 128 {
        return Ok(n);
    }
    for i in 2..10 {
        let b = *bytes.get(*pos).ok_or(Error::Name)?;
        *pos += 1;
        if i == 9 && b > 1 {
            return Err(Error::Name);
        }
        n |= u64::from(b & 127) << (i * 7);
        if b < 128 {
            return Ok(n);
        }
    }
    Err(Error::Name)
}
#[inline]
fn name_entry(bytes: &[u8], pos: &mut usize) -> Result<(usize, Range<usize>)> {
    let word = varint(bytes, pos)?;
    let kind = (word & 7) as usize;
    if kind > 4 {
        return Err(Error::Name);
    }
    let len = usize::try_from(word >> 3).map_err(|_| Error::Limit)?;
    let end = pos.checked_add(len).ok_or(Error::Name)?;
    let payload = bytes.get(*pos..end).ok_or(Error::Name)?;
    if payload.contains(&0) {
        return Err(Error::Name);
    }
    let range = *pos..end;
    *pos = end;
    Ok((kind, range))
}
impl<S: Span> Directory<S> {
    fn empty() -> Self {
        Self {
            names: Default::default(),
            info: vec![],
        }
    }
    #[inline]
    fn group(&mut self, kind: usize) -> &mut Vec<S> {
        match kind {
            0..=3 => &mut self.names[kind],
            4 => &mut self.info,
            _ => unreachable!("validated name kind"),
        }
    }
    fn parse(bytes: &[u8], max_spans: usize, max_span_bytes: usize) -> Result<Self> {
        Self::parse_control::<false>(bytes, max_spans, max_span_bytes, &|| false)
    }
    fn parse_control<const CHECK: bool>(
        bytes: &[u8],
        max_spans: usize,
        max_span_bytes: usize,
        stop: &dyn Fn() -> bool,
    ) -> Result<Self> {
        let max_slots = max_span_bytes / std::mem::size_of::<S>();
        let max_entries = max_spans.min(max_slots);
        let mut directory = Self::empty();
        let mut pos = 0;
        let mut count = 0;
        let mut allocated = 0usize;
        while pos < bytes.len() {
            if CHECK && count & 255 == 0 && stop() {
                return Err(Error::Cancelled);
            }
            let (kind, range) = name_entry(bytes, &mut pos)?;
            if count == max_entries {
                return Err(Error::Limit);
            }
            count += 1;
            let spans = directory.group(kind);
            if spans.len() == spans.capacity() {
                let old = spans.capacity();
                let room = max_slots - allocated;
                if room == 0 {
                    drop(directory);
                    return Self::parse_exact::<CHECK>(bytes, max_entries, max_span_bytes, stop);
                }
                let growth = old.max(4).min(room);
                spans.try_reserve_exact(growth).map_err(|_| Error::Limit)?;
                allocated = allocated
                    .checked_add(spans.capacity() - old)
                    .ok_or(Error::Limit)?;
                if allocated > max_slots {
                    drop(directory);
                    return Self::parse_exact::<CHECK>(bytes, max_entries, max_span_bytes, stop);
                }
            }
            spans.push(S::from_range(range));
        }
        if CHECK && stop() {
            return Err(Error::Cancelled);
        }
        Ok(directory)
    }
    fn parse_exact<const CHECK: bool>(
        bytes: &[u8],
        max_entries: usize,
        max_span_bytes: usize,
        stop: &dyn Fn() -> bool,
    ) -> Result<Self> {
        let mut counts = [0usize; 5];
        let mut pos = 0;
        let mut total = 0;
        while pos < bytes.len() {
            if CHECK && total & 255 == 0 && stop() {
                return Err(Error::Cancelled);
            }
            let (kind, _) = name_entry(bytes, &mut pos)?;
            if total == max_entries {
                return Err(Error::Limit);
            }
            total += 1;
            counts[kind] += 1;
        }
        let mut directory = Self::empty();
        for (spans, count) in directory
            .names
            .iter_mut()
            .chain(std::iter::once(&mut directory.info))
            .zip(counts)
        {
            spans.try_reserve_exact(count).map_err(|_| Error::Limit)?;
        }
        if directory.retained_span_bytes()? > max_span_bytes {
            return Err(Error::Limit);
        }
        let mut pos = 0;
        let mut count = 0;
        while pos < bytes.len() {
            if CHECK && count & 255 == 0 && stop() {
                return Err(Error::Cancelled);
            }
            let (kind, range) = name_entry(bytes, &mut pos)?;
            directory.group(kind).push(S::from_range(range));
            count += 1;
        }
        if CHECK && stop() {
            return Err(Error::Cancelled);
        }
        Ok(directory)
    }
    fn retained_span_bytes(&self) -> Result<usize> {
        self.names
            .iter()
            .chain(std::iter::once(&self.info))
            .try_fold(0usize, |sum, spans| {
                sum.checked_add(
                    spans
                        .capacity()
                        .checked_mul(std::mem::size_of::<S>())
                        .ok_or(Error::Limit)?,
                )
                .ok_or(Error::Limit)
            })
    }
}
impl<'a> Names<'a> {
    pub fn parse(bytes: &'a [u8], max_spans: usize) -> Result<Self> {
        Self::parse_bounded(bytes, max_spans, usize::MAX)
    }
    /// Bound actual retained span capacity. Use the compact directory only
    /// after proving every offset fits u32; exact preflight is a tight-budget
    /// fallback, not the normal parsing path.
    pub fn parse_bounded(bytes: &'a [u8], max_spans: usize, max_span_bytes: usize) -> Result<Self> {
        let directory = if bytes.len() <= u32::MAX as usize {
            NameDirectory::Compact(Directory::parse(bytes, max_spans, max_span_bytes)?)
        } else {
            NameDirectory::Wide(Directory::parse(bytes, max_spans, max_span_bytes)?)
        };
        Ok(Self {
            bytes,
            directory: std::borrow::Cow::Owned(directory),
        })
    }
    pub fn parse_cancelable(
        bytes: &'a [u8],
        max_spans: usize,
        max_span_bytes: usize,
        stop: Option<&dyn Fn() -> bool>,
    ) -> Result<Self> {
        let Some(stop) = stop else {
            return Self::parse_bounded(bytes, max_spans, max_span_bytes);
        };
        if stop() {
            return Err(Error::Cancelled);
        }
        let directory = if bytes.len() <= u32::MAX as usize {
            NameDirectory::Compact(Directory::parse_control::<true>(
                bytes,
                max_spans,
                max_span_bytes,
                stop,
            )?)
        } else {
            NameDirectory::Wide(Directory::parse_control::<true>(
                bytes,
                max_spans,
                max_span_bytes,
                stop,
            )?)
        };
        Ok(Self {
            bytes,
            directory: std::borrow::Cow::Owned(directory),
        })
    }
    pub fn count(&self, kind: usize) -> usize {
        match self.directory.as_ref() {
            NameDirectory::Compact(d) => d.names.get(kind).map_or(0, Vec::len),
            NameDirectory::Wide(d) => d.names.get(kind).map_or(0, Vec::len),
        }
    }
    pub fn get(&self, kind: usize, id: u32) -> Option<&'a [u8]> {
        let id = id as usize;
        let range = match self.directory.as_ref() {
            NameDirectory::Compact(d) => d.names.get(kind)?.get(id)?.range(),
            NameDirectory::Wide(d) => d.names.get(kind)?.get(id)?.range(),
        };
        self.bytes.get(range)
    }
    fn info_at(&self, id: usize) -> &'a [u8] {
        let range = match self.directory.as_ref() {
            NameDirectory::Compact(d) => d.info[id].range(),
            NameDirectory::Wide(d) => d.info[id].range(),
        };
        &self.bytes[range]
    }
    pub fn info(&self) -> impl DoubleEndedIterator<Item = &'a [u8]> + '_ {
        let count = match self.directory.as_ref() {
            NameDirectory::Compact(d) => d.info.len(),
            NameDirectory::Wide(d) => d.info.len(),
        };
        (0..count).map(|id| self.info_at(id))
    }
    pub fn retained_span_bytes(&self) -> Result<usize> {
        match self.directory.as_ref() {
            NameDirectory::Compact(d) => d.retained_span_bytes(),
            NameDirectory::Wide(d) => d.retained_span_bytes(),
        }
    }
    pub fn info_history(&self) -> impl DoubleEndedIterator<Item = InfoEntry<'a>> + '_ {
        self.info().map(InfoEntry::decode)
    }
    pub fn latest_info(&self, key: InfoKey) -> Option<&'a [u8]> {
        self.info_history()
            .rev()
            .find_map(|entry| match entry.recognized {
                Some((k, value)) if k == key => Some(value),
                _ => None,
            })
    }
    pub fn validate(&self, row: Row) -> Result<()> {
        for (kind, id) in [0, 0, 1, 2, 3].into_iter().zip(row.ids) {
            self.get(kind, id).ok_or(Error::Name)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_bitfields_roundtrip() {
        let mut state = 123456789u32;
        for _ in 0..8192 {
            let mut bytes = [0; 56];
            for b in &mut bytes {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                *b = state as u8;
            }
            let index = Index::parse(&bytes).unwrap();
            let view = index.view(0).unwrap();
            let row = view.decode();
            assert_eq!(row.encode().unwrap(), bytes);
            assert_eq!(view.ids(), row.ids);
            assert_eq!(view.flags(), row.flags);
            assert_eq!(view.chess960(), row.chess960);
            assert_eq!(view.dates(), row.dates);
            assert_eq!(view.location(), (row.offset, row.length));
            assert_eq!(view.counts(), row.counts);
            assert_eq!(view.ratings(), row.ratings);
            assert_eq!(view.rating_types(), row.rating_types);
            assert_eq!(view.reported_plies(), row.plies);
            assert_eq!(view.material(), row.material);
            assert_eq!(view.stored_line(), row.stored_line);
            assert_eq!(view.home_pawn_data()[0], row.home_count);
            assert_eq!(&view.home_pawn_data()[1..], &row.home);
            assert_eq!(view.score(), row.result);
            assert_eq!(view.eco(), row.eco);
            assert_eq!(index.row(0), Some(row));
            assert!(index.view(1).is_none());
        }
        assert!(Index::parse(&[0; 55]).is_err());
        assert_eq!(Index::parse(&[]).unwrap().len(), 0);
    }
    #[test]
    fn checked_47_bit_offset_and_blocks() {
        let row = Row {
            offset: 1 << 46,
            length: 131071,
            ..Row::default()
        };
        assert_eq!(Row::decode(&row.encode().unwrap()), row);
        assert_eq!(
            row.body_range(1 << 47).unwrap(),
            (1 << 46)..((1 << 46) + 131071)
        );
        assert_eq!(
            Row {
                offset: 131071,
                length: 2,
                ..row
            }
            .body_range(1 << 47),
            Err(Error::Range)
        );
        assert_eq!(
            Row {
                offset: 1 << 47,
                ..row
            }
            .encode(),
            Err(Error::Limit)
        );
    }
    #[test]
    fn names_interleaving_and_metadata() {
        let b = b"\x08A\x0cX\x09E\x08B\x0aS\x0bR\x14Yz";
        let n = Names::parse(b, 7).unwrap();
        assert_eq!(n.get(0, 1), Some(&b"B"[..]));
        assert_eq!(n.get(1, 0), Some(&b"E"[..]));
        assert_eq!(n.info().collect::<Vec<_>>(), vec![&b"X"[..], &b"Yz"[..]]);
        n.validate(Row {
            ids: [0, 1, 0, 0, 0],
            ..Row::default()
        })
        .unwrap();
        assert_eq!(
            n.validate(Row {
                ids: [0, 2, 0, 0, 0],
                ..Row::default()
            }),
            Err(Error::Name)
        );
        assert!(Names::parse(b, 6).is_err());
        for raw in [&[0x80][..], &[0xff; 10], &[5], &[8, 0], &[16, b'A']] {
            assert!(Names::parse(raw, 99).is_err());
        }
    }
    #[test]
    fn typed_info_history_and_retained_span_budget() {
        let mut bytes = Vec::new();
        for (kind, raw) in [
            (0, &b"A"[..]),
            (4, b"descriptionold"),
            (4, b"futurekey"),
            (0, b"A"),
            (4, b"description"),
            (4, b"flag1abc"),
            (4, b"type7"),
        ] {
            bytes.push((raw.len() as u8) * 8 + kind);
            bytes.extend(raw);
        }
        let budget = 7 * std::mem::size_of::<Range<u32>>();
        assert!(matches!(
            Names::parse_bounded(&bytes, 7, budget - 1),
            Err(Error::Limit)
        ));
        let names = Names::parse_bounded(&bytes, 7, budget).unwrap();
        assert_eq!(names.retained_span_bytes().unwrap(), budget);
        assert_eq!(names.get(0, 0), Some(&b"A"[..]));
        assert_eq!(names.get(0, 1), Some(&b"A"[..]));
        assert_eq!(names.latest_info(InfoKey::Description), Some(&b""[..]));
        assert_eq!(names.latest_info(InfoKey::Flag1), Some(&b"abc"[..]));
        assert_eq!(names.latest_info(InfoKey::Type), Some(&b"7"[..]));
        assert_eq!(names.latest_info(InfoKey::Autoload), None);
        assert_eq!(
            names.info_history().nth(1).unwrap(),
            InfoEntry {
                raw: b"futurekey",
                recognized: None
            }
        );
        assert_eq!(names.info_history().count(), 5);
        let generous = Names::parse_bounded(&bytes, 7, 4096).unwrap();
        for kind in 0..4 {
            for id in 0..8 {
                assert_eq!(generous.get(kind, id), names.get(kind, id));
            }
        }
        assert_eq!(
            generous.info_history().collect::<Vec<_>>(),
            names.info_history().collect::<Vec<_>>()
        );
        assert!(generous.retained_span_bytes().unwrap() <= 4096);
        let wide = Names {
            bytes: &bytes,
            directory: std::borrow::Cow::Owned(NameDirectory::Wide(
                Directory::parse(&bytes, 7, 4096).unwrap(),
            )),
        };
        for kind in 0..4 {
            for id in 0..8 {
                assert_eq!(wide.get(kind, id), names.get(kind, id));
            }
        }
        assert_eq!(
            wide.info_history().collect::<Vec<_>>(),
            names.info_history().collect::<Vec<_>>()
        );
    }
    #[test]
    fn names_longer_than_legacy_and_multibyte_length() {
        let mut b = vec![0x80, 0x20]; // 512 bytes, type 0
        b.extend(vec![b'a'; 512]);
        let n = Names::parse(&b, 1).unwrap();
        assert_eq!(n.get(0, 0).unwrap().len(), 512);
    }
}
