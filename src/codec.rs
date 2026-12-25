// SPDX-License-Identifier: MIT
//! Internal physical codec. Adapted SCID index and move opcode facts from
//! Brett (Markus Hinterreiter and contributors), revision 61cf21fa.
//! See docs/provenance/brett-scid.md and accompanying upstream license.
use gigachess::{
    Board, Color, Move, Role, Square,
    move_event::{MoveAction, MoveEvent},
};
use std::fmt;
#[path = "codec/logical_writer.rs"]
pub(crate) mod logical_writer;
#[allow(dead_code)]
#[path = "research/scid5.rs"]
pub(crate) mod si5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Error {
    Truncated,
    InvalidMagic,
    UnsupportedVersion,
    InvalidIndex,
    InvalidName,
    InvalidMove,
    InvalidVariation,
    InvalidAnnotation,
    AmbiguousLegacyComments,
    InvalidStart,
    UnsupportedVariant,
    MissingEnd,
    ResourceLimit,
    Cancelled,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Entry {
    pub offset: u64,
    pub length: u32,
    pub flags: u32,
    pub var_counts: u16,
    pub white: u32,
    pub black: u32,
    pub event: u32,
    pub site: u32,
    pub round: u32,
    pub date: u32,
    pub event_date: u32,
    pub result: u8,
    pub eco: u16,
    pub white_elo: u16,
    pub black_elo: u16,
    pub white_rating_type: u8,
    pub black_rating_type: u8,
    pub reported_plies: u16,
    pub final_material: u32,
    pub stored_line: u8,
    pub home_pawn_data: [u8; 9],
    pub packed_event_date: u16,
}

pub(crate) struct Index<'a> {
    version: u16,
    entries: &'a [u8],
    header: &'a [u8],
    width: usize,
}
impl<'a> Index<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        let prefix = bytes.get(..17).ok_or(Error::Truncated)?;
        if &prefix[..8] != b"Scid.si\0" {
            return Err(Error::InvalidMagic);
        }
        let version = be_u16(&prefix[8..10]);
        let (header_len, width) = match version {
            300..=399 => (128usize, 46usize),
            400 => (182, 47),
            _ => return Err(Error::UnsupportedVersion),
        };
        let count = be_u24(&prefix[14..17]) as usize;
        let end = count
            .checked_mul(width)
            .and_then(|n| n.checked_add(header_len))
            .ok_or(Error::ResourceLimit)?;
        let header = bytes.get(..header_len).ok_or(Error::Truncated)?;
        let entries = bytes.get(header_len..end).ok_or(Error::Truncated)?;
        // SCID's native reader rejects rows beyond the declared count.
        // Refuse partial trailing rows as well; do not silently lose data.
        if end != bytes.len() {
            return Err(Error::InvalidIndex);
        }
        Ok(Self {
            version,
            entries,
            header,
            width,
        })
    }
    pub fn version(&self) -> u16 {
        self.version
    }
    pub fn len(&self) -> usize {
        self.entries.len() / self.width
    }
    pub fn header(&self) -> &'a [u8] {
        self.header
    }
    pub fn raw_entry(&self, id: usize) -> Option<&'a [u8]> {
        let start = id.checked_mul(self.width)?;
        self.entries.get(start..start.checked_add(self.width)?)
    }
    #[inline]
    pub fn view(&self, id: usize) -> Option<IndexRecord<'a>> {
        self.raw_entry(id).map(|bytes| IndexRecord {
            bytes,
            version: self.version,
        })
    }
    pub fn entry(&self, id: usize) -> Option<Entry> {
        self.view(id).map(IndexRecord::decode)
    }
    pub fn record(&self, id: usize, game_bytes: &'a [u8]) -> Result<&'a [u8]> {
        let (offset, length) = self.view(id).ok_or(Error::InvalidIndex)?.location();
        let start = usize::try_from(offset).map_err(|_| Error::InvalidIndex)?;
        let end = start
            .checked_add(length as usize)
            .ok_or(Error::InvalidIndex)?;
        game_bytes.get(start..end).ok_or(Error::InvalidIndex)
    }
}

/// Validated-width borrowed index row. Selected-field scans do not decode
/// unrelated native metadata, allocate strings, or construct an owned header.
#[derive(Clone, Copy)]
pub(crate) struct IndexRecord<'a> {
    bytes: &'a [u8],
    version: u16,
}
impl<'a> IndexRecord<'a> {
    #[inline]
    fn base(self) -> usize {
        if self.version == 400 { 9 } else { 8 }
    }
    #[inline]
    pub fn bytes(self) -> &'a [u8] {
        self.bytes
    }
    #[inline]
    pub fn location(self) -> (u64, u32) {
        let low = u32::from(be_u16(&self.bytes[4..6]));
        let high = if self.version == 400 {
            u32::from(self.bytes[6] & 0x80) << 9
        } else {
            0
        };
        (u64::from(be_u32(&self.bytes[..4])), low | high)
    }
    #[inline]
    pub fn flags(self) -> u32 {
        let p = self.base() - 2;
        let high = if self.version == 400 {
            u32::from(self.bytes[6] & 0x3f) << 16
        } else {
            0
        };
        high | u32::from(be_u16(&self.bytes[p..p + 2]))
    }
    #[inline]
    pub fn rating_words(self) -> (u16, u16) {
        let p = self.base() + 20;
        (
            be_u16(&self.bytes[p..p + 2]),
            be_u16(&self.bytes[p + 2..p + 4]),
        )
    }
    #[inline]
    pub fn score(self) -> u8 {
        self.bytes[self.base() + 12] >> 4
    }
    #[inline]
    pub fn eco(self) -> u16 {
        let p = self.base() + 14;
        be_u16(&self.bytes[p..p + 2])
    }
    #[inline]
    pub fn game_date(self) -> u32 {
        let p = self.base() + 16;
        be_u32(&self.bytes[p..p + 4]) & 0xfffff
    }
    #[inline]
    pub fn dates(self) -> (u32, u32) {
        let p = self.base() + 16;
        let raw = be_u32(&self.bytes[p..p + 4]);
        let date = raw & 0xfffff;
        (date, decode_event_date(date, raw >> 20))
    }
    #[inline]
    pub fn reported_plies(self) -> u16 {
        let p = self.base() + 28;
        u16::from(self.bytes[p]) | (u16::from(self.bytes[p + 1] & 0xc0) << 2)
    }
    /// Borrow only the native home-pawn signature bytes, masking the
    /// reported-ply high bits. This is raw evidence, not a trusted bound.
    #[inline]
    pub fn home_pawn_data(self) -> [u8; 9] {
        let p = self.base() + 29;
        let mut bytes: [u8; 9] = self.bytes[p..p + 9].try_into().unwrap();
        bytes[0] &= 0x3f;
        bytes
    }
    #[inline]
    pub fn event_id(self) -> u32 {
        let p = self.base();
        ((u32::from(self.bytes[p + 5]) & 0xe0) << 11) | u32::from(be_u16(&self.bytes[p + 6..p + 8]))
    }
    #[inline]
    pub fn name_ids(self) -> [u32; 5] {
        let p = self.base();
        let w = u32::from(self.bytes[p]);
        let h = u32::from(self.bytes[p + 5]);
        [
            ((w & 0xf0) << 12) | u32::from(be_u16(&self.bytes[p + 1..p + 3])),
            ((w & 0x0f) << 16) | u32::from(be_u16(&self.bytes[p + 3..p + 5])),
            self.event_id(),
            ((h & 0x1c) << 14) | u32::from(be_u16(&self.bytes[p + 8..p + 10])),
            ((h & 0x03) << 16) | u32::from(be_u16(&self.bytes[p + 10..p + 12])),
        ]
    }
    #[inline]
    pub fn decode(self) -> Entry {
        decode_entry(self.bytes, self.version)
    }
}

/// Explicit database-wide encoding. No heuristic fallback: a byte sequence
/// valid in two encodings can still denote different text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEncoding {
    #[default]
    Utf8,
    Latin1,
    Windows1252,
}
impl TextEncoding {
    pub fn decode(self, raw: &[u8]) -> Option<std::borrow::Cow<'_, str>> {
        use std::borrow::Cow;
        if self == Self::Utf8 || raw.is_ascii() {
            return std::str::from_utf8(raw).ok().map(Cow::Borrowed);
        }
        let mut text = String::with_capacity(raw.len());
        // Windows-1252 differs from ISO-8859-1 only in this range.
        // Undefined byte positions fail rather than produce a replacement.
        const CP1252: [u16; 32] = [
            0x20ac, 0, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160,
            0x2039, 0x0152, 0, 0x017d, 0, 0, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013,
            0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0, 0x017e, 0x0178,
        ];
        for &b in raw {
            let n = if self == Self::Windows1252 && (0x80..=0x9f).contains(&b) {
                let n = CP1252[usize::from(b - 0x80)];
                if n == 0 {
                    return None;
                }
                n
            } else {
                u16::from(b)
            };
            text.push(char::from_u32(u32::from(n))?);
        }
        Some(Cow::Owned(text))
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Latin1 => "iso-8859-1",
            Self::Windows1252 => "windows-1252",
        }
    }
}

// Preserve original bytes rather than lossy UTF-8 replacement. One arena per
// category, one compact span per native identity; borrowed names on hot paths.
#[derive(Default)]
pub(crate) struct Names {
    tables: [NameTable; 4],
    encoding: TextEncoding,
    // Only allocated for explicitly selected legacy encodings. ASCII
    // remains borrowed from the original raw namebase.
    decoded: [Vec<(u32, String)>; 4],
}
#[derive(Default)]
struct NameTable {
    arena: Vec<u8>,
    spans: Vec<Option<(u32, u8)>>,
}
impl Names {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        Self::parse_bounded(bytes, usize::MAX)
    }
    /// Budget retained expanded name bytes and span capacity. A highly
    /// front-coded input must not allocate an unbounded expanded arena.
    pub fn parse_bounded(bytes: &[u8], max_bytes: usize) -> Result<Self> {
        let h = bytes.get(..36).ok_or(Error::Truncated)?;
        if &h[..8] != b"Scid.sn\0" {
            return Err(Error::InvalidMagic);
        }
        let mut c = Cursor { bytes, pos: 36 };
        let mut names = Self::default();
        let mut used = 0usize;
        for (kind, table) in names.tables.iter_mut().enumerate() {
            let count = be_u24(&h[12 + 3 * kind..15 + 3 * kind]) as usize;
            let max_freq = be_u24(&h[24 + 3 * kind..27 + 3 * kind]);
            let id_width = if count >= 65536 { 3 } else { 2 };
            let freq_width = if max_freq >= 65536 {
                3
            } else if max_freq >= 256 {
                2
            } else {
                1
            };
            if count > c.remaining() / (id_width + freq_width + 1) {
                return Err(Error::Truncated);
            }
            used = used
                .checked_add(
                    count
                        .checked_mul(std::mem::size_of::<Option<(u32, u8)>>())
                        .ok_or(Error::ResourceLimit)?,
                )
                .ok_or(Error::ResourceLimit)?;
            if used > max_bytes {
                return Err(Error::ResourceLimit);
            }
            table
                .spans
                .try_reserve_exact(count)
                .map_err(|_| Error::ResourceLimit)?;
            used = used
                .checked_add(
                    (table.spans.capacity() - count)
                        .checked_mul(std::mem::size_of::<Option<(u32, u8)>>())
                        .ok_or(Error::ResourceLimit)?,
                )
                .ok_or(Error::ResourceLimit)?;
            if used > max_bytes {
                return Err(Error::ResourceLimit);
            }
            table.spans.resize(count, None);
            let mut previous = [0u8; 255];
            let mut previous_len = 0usize;
            for i in 0..count {
                let id = c.uint(id_width)? as usize;
                let _frequency = c.uint(freq_width)?;
                let len = c.byte()? as usize;
                let prefix = if i == 0 { 0 } else { c.byte()? as usize };
                if prefix > len || prefix > previous_len || id >= count || table.spans[id].is_some()
                {
                    return Err(Error::InvalidName);
                }
                previous[prefix..len].copy_from_slice(c.take(len - prefix)?);
                let offset = u32::try_from(table.arena.len()).map_err(|_| Error::ResourceLimit)?;
                let next = table
                    .arena
                    .len()
                    .checked_add(len)
                    .ok_or(Error::ResourceLimit)?;
                let capacity = table.arena.capacity();
                if next > capacity {
                    let available = max_bytes.checked_sub(used).ok_or(Error::ResourceLimit)?;
                    if next - capacity > available {
                        return Err(Error::ResourceLimit);
                    }
                    let target = next
                        .max(capacity.saturating_mul(2))
                        .min(capacity.saturating_add(available));
                    table
                        .arena
                        .try_reserve_exact(target - table.arena.len())
                        .map_err(|_| Error::ResourceLimit)?;
                    used = used
                        .checked_add(table.arena.capacity() - capacity)
                        .ok_or(Error::ResourceLimit)?;
                    if used > max_bytes {
                        return Err(Error::ResourceLimit);
                    }
                }
                table.arena.extend_from_slice(&previous[..len]);
                table.spans[id] = Some((offset, len as u8));
                previous_len = len;
            }
        }
        Ok(names)
    }
    pub fn retained_bytes(&self) -> usize {
        self.tables
            .iter()
            .map(|t| {
                t.arena.capacity() + t.spans.capacity() * std::mem::size_of::<Option<(u32, u8)>>()
            })
            .sum::<usize>()
            + self
                .decoded
                .iter()
                .map(|d| {
                    d.capacity() * std::mem::size_of::<(u32, String)>()
                        + d.iter().map(|(_, s)| s.capacity()).sum::<usize>()
                })
                .sum::<usize>()
    }
    pub fn encoding(&self) -> TextEncoding {
        self.encoding
    }
    pub fn decode_text<'a>(&self, raw: &'a [u8]) -> Option<std::borrow::Cow<'a, str>> {
        self.encoding.decode(raw)
    }
    pub fn text(&self, kind: usize, id: u32) -> Option<&str> {
        self.decode_name(kind, id, self.get(kind, id)?)
    }
    pub fn decode_name<'a>(&'a self, kind: usize, id: u32, raw: &'a [u8]) -> Option<&'a str> {
        if self.encoding == TextEncoding::Utf8 || raw.is_ascii() {
            return std::str::from_utf8(raw).ok();
        }
        let names = &self.decoded[kind];
        let i = names.binary_search_by_key(&id, |x| x.0).ok()?;
        Some(names[i].1.as_str())
    }
    /// Explicit legacy interpretation, retaining the original bytes. Budget
    /// decoded payload and entry capacity independently of input-file bounds.
    pub fn with_encoding(mut self, encoding: TextEncoding, max_extra: usize) -> Result<Self> {
        self.encoding = encoding;
        if encoding == TextEncoding::Utf8 {
            return Ok(self);
        }
        let mut used = 0usize;
        for kind in 0..4 {
            let count = self.count(kind);
            let non_ascii = (0..count)
                .filter(|&id| self.get(kind, id as u32).is_some_and(|r| !r.is_ascii()))
                .count();
            used = used
                .checked_add(
                    non_ascii
                        .checked_mul(std::mem::size_of::<(u32, String)>())
                        .ok_or(Error::ResourceLimit)?,
                )
                .ok_or(Error::ResourceLimit)?;
            if used > max_extra {
                return Err(Error::ResourceLimit);
            }
            self.decoded[kind]
                .try_reserve_exact(non_ascii)
                .map_err(|_| Error::ResourceLimit)?;
            used = used
                .checked_add(
                    (self.decoded[kind].capacity() - non_ascii)
                        .checked_mul(std::mem::size_of::<(u32, String)>())
                        .ok_or(Error::ResourceLimit)?,
                )
                .ok_or(Error::ResourceLimit)?;
            if used > max_extra {
                return Err(Error::ResourceLimit);
            }
            for id in 0..count {
                let raw = self.get(kind, id as u32).ok_or(Error::InvalidName)?;
                if raw.is_ascii() {
                    continue;
                }
                let Some(text) = encoding.decode(raw) else {
                    continue;
                };
                let text = text.into_owned();
                used = used
                    .checked_add(text.capacity())
                    .ok_or(Error::ResourceLimit)?;
                if used > max_extra {
                    return Err(Error::ResourceLimit);
                }
                self.decoded[kind].push((id as u32, text));
            }
        }
        Ok(self)
    }
    pub fn count(&self, kind: usize) -> usize {
        self.tables.get(kind).map_or(0, |t| t.spans.len())
    }
    pub fn get(&self, kind: usize, id: u32) -> Option<&[u8]> {
        let t = self.tables.get(kind)?;
        let (start, len) = (*t.spans.get(id as usize)?)?;
        let start = start as usize;
        t.arena.get(start..start.checked_add(len as usize)?)
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Cursor<'a> {
    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.pos.checked_add(n).ok_or(Error::Truncated)?;
        let s = self.bytes.get(self.pos..end).ok_or(Error::Truncated)?;
        self.pos = end;
        Ok(s)
    }
    #[inline(always)]
    fn byte(&mut self) -> Result<u8> {
        let b = *self.bytes.get(self.pos).ok_or(Error::Truncated)?;
        self.pos += 1;
        Ok(b)
    }
    /// Look ahead only across the physical suffix attached to the current
    /// move. A NAG owns its following byte, even when that byte is 13.
    /// This is a state-retention hint, never a substitute for decoding:
    /// malformed/truncated suffixes are still rejected by the real parser.
    #[inline(always)]
    fn followed_by_variation(&self) -> bool {
        let Some(&first) = self.bytes.get(self.pos) else {
            return false;
        };
        if first == 13 {
            return true;
        }
        if first != 11 && first != 12 {
            return false;
        }
        self.followed_by_variation_slow()
    }
    #[cold]
    #[inline(never)]
    fn followed_by_variation_slow(&self) -> bool {
        let mut rest = &self.bytes[self.pos..];
        while let Some(&byte) = rest.first() {
            match byte {
                13 => return true,
                11 => {
                    let Some(tail) = rest.get(2..) else {
                        return false;
                    };
                    rest = tail;
                }
                12 => rest = &rest[1..],
                _ => return false,
            }
        }
        false
    }
    fn uint(&mut self, n: usize) -> Result<u32> {
        Ok(self
            .take(n)?
            .iter()
            .fold(0, |v, b| (v << 8) | u32::from(*b)))
    }
    fn cstring(&mut self) -> Result<&'a [u8]> {
        let n = self.bytes[self.pos..]
            .iter()
            .position(|&b| b == 0)
            .ok_or(Error::Truncated)?;
        let s = self.take(n)?;
        self.byte()?;
        Ok(s)
    }
}

#[derive(Clone, Copy, Debug)]
struct PieceLists {
    squares: [[u8; 16]; 2],
    roles: [[Role; 16]; 2],
    counts: [u8; 2],
    slots: [u8; 64],
}
fn color_index(c: Color) -> usize {
    if c == Color::White { 0 } else { 1 }
}
const STD_ROLES: [Role; 16] = [
    Role::King,
    Role::Rook,
    Role::Knight,
    Role::Bishop,
    Role::Queen,
    Role::Bishop,
    Role::Knight,
    Role::Rook,
    Role::Pawn,
    Role::Pawn,
    Role::Pawn,
    Role::Pawn,
    Role::Pawn,
    Role::Pawn,
    Role::Pawn,
    Role::Pawn,
];
impl PieceLists {
    const fn empty() -> Self {
        Self {
            squares: [[0; 16]; 2],
            roles: [[Role::Pawn; 16]; 2],
            counts: [0; 2],
            slots: [255; 64],
        }
    }
    const fn standard() -> Self {
        let mut s = Self::empty();
        s.squares = [
            [4, 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            [
                60, 56, 57, 58, 59, 61, 62, 63, 48, 49, 50, 51, 52, 53, 54, 55,
            ],
        ];
        s.roles = [STD_ROLES, STD_ROLES];
        s.counts = [16; 2];
        let mut c = 0;
        while c < 2 {
            let mut i = 0;
            while i < 16 {
                s.slots[s.squares[c][i] as usize] = i as u8;
                i += 1;
            }
            c += 1;
        }
        s
    }
    fn from_board(b: &Board) -> Result<Self> {
        let mut s = Self::empty();
        for rank in (0..8).rev() {
            for file in 0..8 {
                let sq = Square::from_coords(file, rank);
                let Some(p) = b.piece_at(sq) else { continue };
                let c = color_index(p.color);
                let n = s.counts[c] as usize;
                if n == 16 {
                    return Err(Error::InvalidStart);
                }
                let slot = if p.role == Role::King {
                    if n > 0 {
                        let old = s.squares[c][0];
                        s.squares[c][n] = old;
                        s.roles[c][n] = s.roles[c][0];
                        s.slots[old as usize] = n as u8;
                    }
                    0
                } else {
                    n
                };
                s.squares[c][slot] = sq.index() as u8;
                s.roles[c][slot] = p.role;
                s.slots[sq.index()] = slot as u8;
                s.counts[c] += 1;
            }
        }
        Ok(s)
    }
    #[cfg(test)]
    fn get(&self, c: usize, i: usize) -> Result<Square> {
        if i >= self.counts[c] as usize {
            return Err(Error::InvalidMove);
        }
        Ok(Square::new(self.squares[c][i]))
    }
    #[inline]
    fn get_with_role(&self, c: usize, i: usize) -> Result<(Square, Role)> {
        if i >= self.counts[c] as usize {
            return Err(Error::InvalidMove);
        }
        Ok((Square::new(self.squares[c][i]), self.roles[c][i]))
    }
    #[inline]
    fn slot(&self, c: usize, sq: Square) -> Result<usize> {
        let i = self.slots[sq.index()] as usize;
        if i >= self.counts[c] as usize || self.squares[c][i] != sq.index() as u8 {
            return Err(Error::InvalidMove);
        }
        Ok(i)
    }
    #[inline]
    fn remove(&mut self, c: usize, sq: Square) -> Result<()> {
        let i = self.slot(c, sq)?;
        let last = self.counts[c] as usize - 1;
        let tail = self.squares[c][last];
        let tail_role = self.roles[c][last];
        self.squares[c][i] = tail;
        self.roles[c][i] = tail_role;
        self.slots[tail as usize] = i as u8;
        self.counts[c] -= 1;
        self.slots[sq.index()] = 255;
        Ok(())
    }
    fn relocate(&mut self, c: usize, from: Square, to: Square, resulting_role: Role) -> Result<()> {
        let i = self.slot(c, from)?;
        self.squares[c][i] = to.index() as u8;
        self.roles[c][i] = resulting_role;
        self.slots[from.index()] = 255;
        self.slots[to.index()] = i as u8;
        Ok(())
    }
    fn apply(&mut self, event: MoveEvent) -> Result<()> {
        let c = color_index(event.side);
        if let MoveAction::Piece {
            from,
            to,
            resulting_role,
            captured,
            castle_rook,
            ..
        } = event.action
        {
            if let Some(v) = captured {
                self.remove(1 - c, v.square)?;
            }
            if let Some(r) = castle_rook {
                // Resolve both slots before changing either square. Chess960
                // can swap origins or leave one of the pieces stationary.
                let king_slot = self.slot(c, from)?;
                let rook_slot = self.slot(c, r.from)?;
                if king_slot == rook_slot || to == r.to {
                    return Err(Error::InvalidMove);
                }
                self.slots[from.index()] = 255;
                self.slots[r.from.index()] = 255;
                self.squares[c][king_slot] = to.index() as u8;
                self.squares[c][rook_slot] = r.to.index() as u8;
                self.slots[to.index()] = king_slot as u8;
                self.slots[r.to.index()] = rook_slot as u8;
            } else {
                self.relocate(c, from, to, resulting_role)?;
            }
        }
        Ok(())
    }
    #[inline]
    fn apply_decoded(
        &mut self,
        c: usize,
        decoded: &DecodedMove,
        direct_capture: bool,
    ) -> Result<()> {
        match *decoded {
            DecodedMove::Null => Ok(()),
            DecodedMove::Castle {
                slot: king_slot,
                from,
                rook_from,
                king_to,
                rook_to,
                ..
            } => {
                let rook_slot = self.slot(c, rook_from)?;
                if king_slot == rook_slot || king_to == rook_to {
                    return Err(Error::InvalidMove);
                }
                self.slots[from.index()] = 255;
                self.slots[rook_from.index()] = 255;
                self.squares[c][king_slot] = king_to.index() as u8;
                self.squares[c][rook_slot] = rook_to.index() as u8;
                self.slots[king_to.index()] = king_slot as u8;
                self.slots[rook_to.index()] = rook_slot as u8;
                Ok(())
            }
            DecodedMove::Normal {
                slot,
                role,
                from,
                to,
                promotion,
                ..
            } => {
                if direct_capture {
                    self.remove(1 - c, to)?;
                } else if role == Role::Pawn && from.file() != to.file() {
                    let ep_sq = Square::new(if c == 0 {
                        (to.index() as u8) - 8
                    } else {
                        (to.index() as u8) + 8
                    });
                    self.remove(1 - c, ep_sq)?;
                }
                self.squares[c][slot] = to.index() as u8;
                if let Some(promo) = promotion {
                    self.roles[c][slot] = promo;
                }
                self.slots[from.index()] = 255;
                self.slots[to.index()] = slot as u8;
                Ok(())
            }
        }
    }
    #[inline]
    fn apply_decoded_sq(
        &mut self,
        c: usize,
        decoded: &DecodedMove,
        captured_sq: Option<Square>,
    ) -> Result<()> {
        match *decoded {
            DecodedMove::Null => Ok(()),
            DecodedMove::Castle {
                slot: king_slot,
                from,
                rook_from,
                king_to,
                rook_to,
                ..
            } => {
                let rook_slot = self.slot(c, rook_from)?;
                if king_slot == rook_slot || king_to == rook_to {
                    return Err(Error::InvalidMove);
                }
                self.slots[from.index()] = 255;
                self.slots[rook_from.index()] = 255;
                self.squares[c][king_slot] = king_to.index() as u8;
                self.squares[c][rook_slot] = rook_to.index() as u8;
                self.slots[king_to.index()] = king_slot as u8;
                self.slots[rook_to.index()] = rook_slot as u8;
                Ok(())
            }
            DecodedMove::Normal {
                slot,
                from,
                to,
                promotion,
                ..
            } => {
                if let Some(sq) = captured_sq {
                    self.remove(1 - c, sq)?;
                }
                self.squares[c][slot] = to.index() as u8;
                if let Some(promo) = promotion {
                    self.roles[c][slot] = promo;
                }
                self.slots[from.index()] = 255;
                self.slots[to.index()] = slot as u8;
                Ok(())
            }
        }
    }
}

#[derive(Clone, Copy)]
enum DecodedMove {
    Null,
    Castle {
        slot: usize,
        from: Square,
        rook_from: Square,
        king_to: Square,
        rook_to: Square,
        word: Move,
    },
    Normal {
        slot: usize,
        role: Role,
        from: Square,
        to: Square,
        promotion: Option<Role>,
        word: Move,
    },
}
impl DecodedMove {
    #[inline]
    fn word(&self) -> Move {
        match *self {
            Self::Null => Move::NULL,
            Self::Castle { word, .. } | Self::Normal { word, .. } => word,
        }
    }
    #[inline]
    fn to_event(self, side: Color, direct_cap: Option<gigachess::Piece>) -> MoveEvent {
        match self {
            Self::Null => MoveEvent {
                side,
                encoded: Move::NULL,
                action: MoveAction::Null,
            },
            Self::Castle {
                from,
                rook_from,
                king_to,
                rook_to,
                word,
                ..
            } => MoveEvent {
                side,
                encoded: word,
                action: MoveAction::Piece {
                    mover: gigachess::Piece::new(side, Role::King),
                    from,
                    to: king_to,
                    resulting_role: Role::King,
                    captured: None,
                    castle_rook: Some(gigachess::move_event::RookMove {
                        from: rook_from,
                        to: rook_to,
                    }),
                },
            },
            Self::Normal {
                role,
                from,
                to,
                promotion,
                word,
                ..
            } => {
                let captured = if let Some(piece) = direct_cap {
                    Some(gigachess::move_event::CapturedPiece { square: to, piece })
                } else if role == Role::Pawn && from.file() != to.file() {
                    let sq = Square::new(if side == Color::White {
                        (to.index() as u8) - 8
                    } else {
                        (to.index() as u8) + 8
                    });
                    Some(gigachess::move_event::CapturedPiece {
                        square: sq,
                        piece: gigachess::Piece::new(side.other(), Role::Pawn),
                    })
                } else {
                    None
                };
                MoveEvent {
                    side,
                    encoded: word,
                    action: MoveAction::Piece {
                        mover: gigachess::Piece::new(side, role),
                        from,
                        to,
                        resulting_role: promotion.unwrap_or(role),
                        captured,
                        castle_rook: None,
                    },
                }
            }
        }
    }
}

fn square(n: i32) -> Result<Square> {
    if (0..64).contains(&n) {
        Ok(Square::new(n as u8))
    } else {
        Err(Error::InvalidMove)
    }
}
fn rook_target(from: Square, code: u8) -> Square {
    if code >= 8 {
        Square::from_coords(from.file(), code - 8)
    } else {
        Square::from_coords(code, from.rank())
    }
}
// The physical opcode geometry follows Brett. Canonical moves2 creation
// and rule checking use GigaChess, without generating the full legal list.
#[inline]
fn decode_move(
    b: &Board,
    lists: &PieceLists,
    byte: u8,
    cursor: &mut Cursor<'_>,
) -> Result<DecodedMove> {
    let side = b.turn();
    let slot = (byte >> 4) as usize;
    let (from, role) = lists.get_with_role(color_index(side), slot)?;
    let code = byte & 15;
    let f = from.index() as i32;
    let (to, promotion) = match role {
        Role::Pawn => {
            const DIFF: [i32; 16] = [7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 16];
            let d = DIFF[code as usize] * if side == Color::White { 1 } else { -1 };
            let pr = match code {
                3..=5 => Some(Role::Queen),
                6..=8 => Some(Role::Rook),
                9..=11 => Some(Role::Bishop),
                12..=14 => Some(Role::Knight),
                _ => None,
            };
            (square(f + d)?, pr)
        }
        Role::Bishop => {
            let d = i32::from(code & 7) - i32::from(from.file());
            (square(f + if code >= 8 { -7 * d } else { 9 * d })?, None)
        }
        Role::Knight => {
            const DIFF: [i32; 9] = [0, -17, -15, -10, -6, 6, 10, 15, 17];
            let d = *DIFF
                .get(code as usize)
                .filter(|&&d| d != 0)
                .ok_or(Error::InvalidMove)?;
            (square(f + d)?, None)
        }
        Role::Rook => (rook_target(from, code), None),
        Role::Queen => {
            let to = if code == from.file() {
                let to = square(i32::from(cursor.byte()?) - 64)?;
                if from.file().abs_diff(to.file()) != from.rank().abs_diff(to.rank()) {
                    return Err(Error::InvalidMove);
                }
                to
            } else {
                rook_target(from, code)
            };
            (to, None)
        }
        Role::King => match code {
            0 => return Ok(DecodedMove::Null),
            1..=8 => {
                const DIFF: [i32; 9] = [0, -9, -8, -7, -1, 1, 7, 8, 9];
                (square(f + DIFF[code as usize])?, None)
            }
            9 | 10 => {
                let kingside = code == 10;
                let right = gigachess::types::castle_right_bit(side, kingside);
                if b.castling_rights() & (1 << right) == 0 {
                    return Err(Error::InvalidMove);
                }
                let rook_from = b.castling_rook_square(right);
                if from == rook_from
                    || (b.piece_bb(side, Role::Rook) & (1u64 << rook_from.index())) == 0
                {
                    return Err(Error::InvalidMove);
                }
                let rank = from.rank();
                let king_to = Square::from_coords(if kingside { 6 } else { 2 }, rank);
                let rook_to = Square::from_coords(if kingside { 5 } else { 3 }, rank);
                return Ok(DecodedMove::Castle {
                    slot,
                    from,
                    rook_from,
                    king_to,
                    rook_to,
                    word: Move::quiet(from, rook_from),
                });
            }
            _ => return Err(Error::InvalidMove),
        },
    };
    if from == to || (b.occ_color(side) & (1u64 << to.index())) != 0 {
        return Err(Error::InvalidMove);
    }
    Ok(DecodedMove::Normal {
        slot,
        role,
        from,
        to,
        promotion,
        word: Move::new(from, to, promotion),
    })
}

#[derive(Clone, Copy)]
struct State {
    board: Board,
    lists: PieceLists,
    ply: u32,
}
#[derive(Clone, Copy)]
struct Frame {
    current: State,
    parent: Option<State>,
}
#[derive(Default)]
pub(crate) struct Scratch {
    stack: Vec<Frame>,
}
#[derive(Debug)]
pub(crate) enum Event<'a, 'b> {
    Tag {
        code: u8,
        name: Option<&'a [u8]>,
        value: &'a [u8],
    },
    Start {
        flags: u8,
        board: &'b Board,
    },
    Move {
        word: Move,
        ply: u32,
        depth: usize,
        board: &'b Board,
        before: &'b Board,
        facts: MoveEvent,
    },
    Nag(u8),
    CommentMark,
    VariationStart {
        board: &'b Board,
        ply: u32,
    },
    VariationEnd {
        board: &'b Board,
        ply: u32,
    },
    CommentBytes {
        bytes: &'a [u8],
        board: &'b Board,
        ply: u32,
    },
}
/// Stable physical traversal ordinal, zero is the game start. Every move
/// and variation start has one ordinal; returning from a variation restores
/// the enclosing move target. Not a portable record identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AnnotationTarget(pub u32);

#[derive(Default)]
pub(crate) struct AnnotationScratch {
    moves: Scratch,
    marks: Vec<AnnotationTarget>,
    parents: Vec<AnnotationTarget>,
}

#[derive(Debug)]
pub(crate) enum AnnotatedEvent<'a, 'b> {
    Physical {
        target: AnnotationTarget,
        event: Event<'a, 'b>,
    },
    Comment {
        target: AnnotationTarget,
        bytes: &'a [u8],
    },
}

/// Narrow projection events deliberately hide all post-start Board values:
/// the fast checked replay does not maintain hash/checker caches.
#[derive(Debug)]
pub(crate) enum ProjectionEvent<'a, 'b> {
    Tag {
        code: u8,
        name: Option<&'a [u8]>,
        value: &'a [u8],
    },
    Start {
        flags: u8,
        board: &'b Board,
    },
    Move {
        word: Move,
        ply: u32,
        depth: usize,
        facts: MoveEvent,
    },
    Nag(u8),
    CommentMark,
    VariationStart {
        ply: u32,
    },
    VariationEnd {
        ply: u32,
    },
    CommentBytes {
        bytes: &'a [u8],
        ply: u32,
    },
}
#[derive(Debug)]
pub(crate) enum AnnotatedProjection<'a, 'b> {
    Physical {
        target: AnnotationTarget,
        event: ProjectionEvent<'a, 'b>,
    },
    Comment {
        target: AnnotationTarget,
        bytes: &'a [u8],
    },
}
impl<'a, 'b> From<AnnotatedEvent<'a, 'b>> for AnnotatedProjection<'a, 'b> {
    fn from(item: AnnotatedEvent<'a, 'b>) -> Self {
        match item {
            AnnotatedEvent::Comment { target, bytes } => Self::Comment { target, bytes },
            AnnotatedEvent::Physical { target, event } => {
                let event = match event {
                    Event::Tag { code, name, value } => ProjectionEvent::Tag { code, name, value },
                    Event::Start { flags, board } => ProjectionEvent::Start { flags, board },
                    Event::Move {
                        word,
                        ply,
                        depth,
                        facts,
                        ..
                    } => ProjectionEvent::Move {
                        word,
                        ply,
                        depth,
                        facts,
                    },
                    Event::Nag(n) => ProjectionEvent::Nag(n),
                    Event::CommentMark => ProjectionEvent::CommentMark,
                    Event::VariationStart { ply, .. } => ProjectionEvent::VariationStart { ply },
                    Event::VariationEnd { ply, .. } => ProjectionEvent::VariationEnd { ply },
                    Event::CommentBytes { bytes, ply, .. } => {
                        ProjectionEvent::CommentBytes { bytes, ply }
                    }
                };
                Self::Physical { target, event }
            }
        }
    }
}
/// Strict annotation pass: borrow comment bytes, associate them with game,
/// move or variation start, keep every raw NAG and tag. No strings/trees.
/// A caller must discard provisional output on error.
pub(crate) fn scan_annotated<'a>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    visit: impl for<'b> FnMut(AnnotatedEvent<'a, 'b>),
) -> Result<()> {
    scan_annotated_with_variant::<false>(bytes, scratch, false, visit)
}
pub(crate) fn scan_annotated_with_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    chess960: bool,
    visit: impl for<'b> FnMut(AnnotatedEvent<'a, 'b>),
) -> Result<()> {
    scan_annotated_control::<SI5, false, true, true, true>(
        bytes,
        scratch,
        chess960,
        &|| false,
        visit,
    )
}
pub(crate) fn scan_annotated_cancelable<'a>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    stop: Option<&dyn Fn() -> bool>,
    visit: impl for<'b> FnMut(AnnotatedEvent<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_annotated_control::<false, true, true, true, true>(
            bytes, scratch, false, stop, visit,
        ),
        None => scan_annotated(bytes, scratch, visit),
    }
}
/// Explicit generation-aware cancellation, with unchanged legacy specialization.
pub(crate) fn scan_annotated_variant_cancelable<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    visit: impl for<'b> FnMut(AnnotatedEvent<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_annotated_control::<SI5, true, true, true, true>(
            bytes, scratch, chess960, stop, visit,
        ),
        None => scan_annotated_with_variant::<SI5>(bytes, scratch, chess960, visit),
    }
}
/// Internal moves2/annotation projection only. All moves remain checked.
/// Only the fully initialized start board is visible to the consumer.
/// Discard provisional output on failure.
pub(crate) fn scan_projection_cancelable<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    mut visit: impl for<'b> FnMut(AnnotatedProjection<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_annotated_control::<SI5, true, false, false, true>(
            bytes,
            scratch,
            chess960,
            stop,
            |event| visit(event.into()),
        ),
        None => scan_annotated_control::<SI5, false, false, false, true>(
            bytes,
            scratch,
            chess960,
            &|| false,
            |event| visit(event.into()),
        ),
    }
}
/// Word-only owned record projection: skips `MoveEvent`, `before` copies,
/// Zobrist hashing and `checkers` across both legacy and SI5 families while
/// validating every move and variation boundary identically.
pub(crate) fn scan_owned_projection<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    mut visit: impl for<'b> FnMut(AnnotatedProjection<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_annotated_control::<SI5, true, false, false, false>(
            bytes,
            scratch,
            chess960,
            stop,
            |event| visit(event.into()),
        ),
        None => scan_annotated_control::<SI5, false, false, false, false>(
            bytes,
            scratch,
            chess960,
            &|| false,
            |event| visit(event.into()),
        ),
    }
}
fn scan_annotated_control<
    'a,
    const SI5: bool,
    const CHECK: bool,
    const CACHES: bool,
    const BEFORE: bool,
    const FACTS: bool,
>(
    bytes: &'a [u8],
    scratch: &mut AnnotationScratch,
    chess960: bool,
    stop: &dyn Fn() -> bool,
    mut visit: impl for<'b> FnMut(AnnotatedEvent<'a, 'b>),
) -> Result<()> {
    scratch.marks.clear();
    scratch.parents.clear();
    let mut target = AnnotationTarget(0);
    let mut last = 0u32;
    let mut variation = false;
    let mut tail = &[][..];
    let mut failure = None;
    scan_control::<SI5, CHECK, false, CACHES, BEFORE, FACTS>(
        bytes,
        &mut scratch.moves,
        chess960,
        stop,
        |event| {
            if failure.is_some() {
                return false;
            }
            let updated = (|| -> Result<()> {
                match &event {
                    Event::Move { .. } | Event::VariationStart { .. } => {
                        if matches!(event, Event::VariationStart { .. }) {
                            variation = true;
                            scratch
                                .parents
                                .try_reserve(1)
                                .map_err(|_| Error::ResourceLimit)?;
                            scratch.parents.push(target);
                        }
                        last = last.checked_add(1).ok_or(Error::ResourceLimit)?;
                        target = AnnotationTarget(last);
                    }
                    Event::VariationEnd { .. } => {
                        target = scratch.parents.pop().ok_or(Error::InvalidVariation)?;
                    }
                    Event::CommentMark => {
                        if scratch.marks.last().is_some_and(|x| x.0 >= target.0) {
                            // Noncanonical repeated or out-of-order targets need
                            // independent historical format evidence, not guessing.
                            return Err(Error::InvalidAnnotation);
                        }
                        scratch
                            .marks
                            .try_reserve(1)
                            .map_err(|_| Error::ResourceLimit)?;
                        scratch.marks.push(target);
                    }
                    Event::CommentBytes { bytes, .. } => tail = bytes,
                    _ => {}
                }
                Ok(())
            })();
            if let Err(e) = updated {
                failure = Some(e);
                return false;
            }
            visit(AnnotatedEvent::Physical { target, event });
            false
        },
    )?;
    if let Some(e) = failure {
        return Err(e);
    }
    let mut cursor = Cursor {
        bytes: tail,
        pos: 0,
    };
    for (i, &target) in scratch.marks.iter().enumerate() {
        if CHECK && i & 63 == 0 && stop() {
            return Err(Error::Cancelled);
        }
        let comment = cursor.cstring().map_err(|_| Error::InvalidAnnotation)?;
        visit(AnnotatedEvent::Comment {
            target,
            bytes: comment,
        });
    }
    if cursor.remaining() != 0 {
        // Legacy unmarked/hybrid strings are defined for sequential nodes.
        // Variation end-marker traversal differs between historical readers;
        // do not silently misattach those strings until oracle-qualified.
        if variation {
            return Err(Error::AmbiguousLegacyComments);
        }
        let mut next = scratch.marks.last().map_or(0, |t| t.0 + 1);
        while cursor.remaining() != 0 {
            if CHECK && next & 63 == 0 && stop() {
                return Err(Error::Cancelled);
            }
            if next > last {
                return Err(Error::InvalidAnnotation);
            }
            let comment = cursor.cstring().map_err(|_| Error::InvalidAnnotation)?;
            visit(AnnotatedEvent::Comment {
                target: AnnotationTarget(next),
                bytes: comment,
            });
            next += 1;
        }
    }
    if CHECK && stop() {
        return Err(Error::Cancelled);
    }
    Ok(())
}

// Raw streaming physical events. Comment association and portable exchange
// remain separate tasks. A successful scan validates the complete move stream,
// not the complete logical record. Scratch is reused across games.
pub(crate) fn scan<'a>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    scan_with_variant::<false>(bytes, scratch, false, visit)
}
/// Isolated SI5 research path: the index variant is authoritative.
/// Const specialization keeps legacy per-move execution unchanged.
pub(crate) fn scan_with_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    scan_control::<SI5, false, false, true, true, true>(
        bytes,
        scratch,
        chess960,
        &|| false,
        |event| {
            visit(event);
            false
        },
    )
}
/// Cancellation-aware traversal without adding polling to uncancelled hot paths.
/// On cancellation provisional events must be discarded, as on decode errors.
pub(crate) fn scan_cancelable<'a>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    stop: Option<&dyn Fn() -> bool>,
    visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    scan_variant_cancelable::<false>(bytes, scratch, false, stop, visit)
}
pub(crate) fn scan_variant_cancelable<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_control::<SI5, true, false, true, true, true>(
            bytes,
            scratch,
            chess960,
            stop,
            |event| {
                visit(event);
                false
            },
        ),
        None => scan_with_variant::<SI5>(bytes, scratch, chess960, visit),
    }
}
/// Demand-specialized board traversal for post-move/start board predicates that
/// need neither `before` copies, `MoveEvent` facts, Zobrist hash nor `checkers`
/// (e.g. `ExactPosition` and `OpeningExplorer`). Full suffix legality is still checked.
pub(crate) fn scan_post_boards_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_control::<SI5, true, false, false, false, false>(
            bytes,
            scratch,
            chess960,
            stop,
            |event| {
                visit(event);
                false
            },
        ),
        None => scan_control::<SI5, false, false, false, false, false>(
            bytes,
            scratch,
            chess960,
            &|| false,
            |event| {
                visit(event);
                false
            },
        ),
    }
}
/// Certified-prefix counterpart of [`scan_post_boards_variant`].
pub(crate) fn scan_post_boards_prefix_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    visit: impl for<'b> FnMut(Event<'a, 'b>) -> bool,
) -> Result<()> {
    match stop {
        Some(stop) => scan_control::<SI5, true, true, false, false, false>(
            bytes, scratch, chess960, stop, visit,
        ),
        None => scan_control::<SI5, false, true, false, false, false>(
            bytes,
            scratch,
            chess960,
            &|| false,
            visit,
        ),
    }
}
/// Demand-specialized traversal delivering post-move boards and validated
/// `MoveEvent` facts without `before` 96-byte copies, Zobrist hash or checkers.
pub(crate) fn scan_post_boards_events_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    match stop {
        Some(stop) => scan_control::<SI5, true, false, false, false, true>(
            bytes,
            scratch,
            chess960,
            stop,
            |event| {
                visit(event);
                false
            },
        ),
        None => scan_control::<SI5, false, false, false, false, true>(
            bytes,
            scratch,
            chess960,
            &|| false,
            |event| {
                visit(event);
                false
            },
        ),
    }
}
/// Demand-specialized traversal for board queries that read `before` and `board`
/// without needing `MoveEvent` facts, Zobrist hash or `checkers`.
pub(crate) fn scan_query_boards_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    needs_checkers: bool,
    stop: Option<&dyn Fn() -> bool>,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    if needs_checkers {
        match stop {
            Some(stop) => scan_control::<SI5, true, false, true, true, false>(
                bytes,
                scratch,
                chess960,
                stop,
                |event| {
                    visit(event);
                    false
                },
            ),
            None => scan_control::<SI5, false, false, true, true, false>(
                bytes,
                scratch,
                chess960,
                &|| false,
                |event| {
                    visit(event);
                    false
                },
            ),
        }
    } else {
        match stop {
            Some(stop) => scan_control::<SI5, true, false, false, true, false>(
                bytes,
                scratch,
                chess960,
                stop,
                |event| {
                    visit(event);
                    false
                },
            ),
            None => scan_control::<SI5, false, false, false, true, false>(
                bytes,
                scratch,
                chess960,
                &|| false,
                |event| {
                    visit(event);
                    false
                },
            ),
        }
    }
}
/// Prefix traversal for a body already fully validated under an immutable
/// source certificate. A true callback stops successfully, not cancellation.
/// Do not use for unverified bodies or annotation/witness inventory.
pub(crate) fn scan_validated_prefix<'a>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    stop: Option<&dyn Fn() -> bool>,
    visit: impl for<'b> FnMut(Event<'a, 'b>) -> bool,
) -> Result<()> {
    scan_validated_prefix_variant::<false>(bytes, scratch, false, stop, visit)
}
pub(crate) fn scan_validated_prefix_variant<'a, const SI5: bool>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    stop: Option<&dyn Fn() -> bool>,
    visit: impl for<'b> FnMut(Event<'a, 'b>) -> bool,
) -> Result<()> {
    match stop {
        Some(stop) => {
            scan_control::<SI5, true, true, true, true, true>(bytes, scratch, chess960, stop, visit)
        }
        None => scan_control::<SI5, false, true, true, true, true>(
            bytes,
            scratch,
            chess960,
            &|| false,
            visit,
        ),
    }
}

fn scan_control<
    'a,
    const SI5: bool,
    const CHECK: bool,
    const PREFIX: bool,
    const CACHES: bool,
    const BEFORE: bool,
    const FACTS: bool,
>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    chess960: bool,
    stop: &dyn Fn() -> bool,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>) -> bool,
) -> Result<()> {
    // In full traversal PREFIX is false at compile time. Always deliver
    // events; only the certified prefix path can stop successfully.
    macro_rules! emit {
        ($event:expr) => {{
            let done = visit($event);
            if PREFIX && done {
                if CHECK && stop() {
                    return Err(Error::Cancelled);
                }
                return Ok(());
            }
        }};
    }
    scratch.stack.clear();
    let mut c = Cursor { bytes, pos: 0 };
    let mut tag_fen = None;
    let mut declared_variant = None;
    let mut next_check = 0;
    loop {
        if CHECK && c.pos >= next_check {
            if stop() {
                return Err(Error::Cancelled);
            }
            next_check = c.pos.saturating_add(64);
        }
        let code = c.byte()?;
        if code == 0 {
            break;
        }
        let name = if code <= 240 {
            Some(c.take(code as usize)?)
        } else {
            None
        };
        let len = if code == 255 { 3 } else { c.byte()? as usize };
        let value = c.take(len)?;
        if name.is_some_and(|n| n.eq_ignore_ascii_case(b"Variant")) && !value.is_empty() {
            let standard =
                value.eq_ignore_ascii_case(b"Standard") || value.eq_ignore_ascii_case(b"Chess");
            let declared_960 = value.eq_ignore_ascii_case(b"Chess960");
            if !(standard || SI5 && declared_960) {
                return Err(Error::UnsupportedVariant);
            }
            if SI5 {
                if chess960 && standard || declared_variant.is_some_and(|old| old != declared_960) {
                    return Err(Error::InvalidStart);
                }
                declared_variant = Some(declared_960);
            }
        }
        if name.is_some_and(|n| n.eq_ignore_ascii_case(b"FEN")) {
            tag_fen = Some(value);
        }
        emit!(Event::Tag { code, name, value });
    }
    let flags = c.byte()?;
    let fen = if flags & 1 != 0 {
        Some(c.cstring()?)
    } else {
        tag_fen
    };
    // The pinned SCID producer writes the index bit for castling geometry:
    // on standard-compatible Chess960 starts it may clear that bit while
    // retaining the explicit Variant tag (verified independently, rows
    // 28, 34, 84, 90 of the geometry fixture). Preserve the declared ruleset,
    // but never reinterpret a nonstandard geometry under a cleared bit.
    let effective_960 = chess960 || SI5 && declared_variant == Some(true);
    let board = if let Some(fen) = fen {
        let fen = std::str::from_utf8(fen).map_err(|_| Error::InvalidStart)?;
        if SI5 {
            let physical = gigachess::fen::parse_fen_with_variant(
                fen,
                if chess960 {
                    gigachess::Variant::Chess960
                } else {
                    gigachess::Variant::Standard
                },
            )
            .map_err(|_| Error::InvalidStart)?;
            if effective_960 && !chess960 {
                physical
                    .with_variant(gigachess::Variant::Chess960)
                    .map_err(|_| Error::InvalidStart)?
            } else {
                physical
            }
        } else {
            gigachess::fen::parse_fen(fen).map_err(|_| Error::InvalidStart)?
        }
    } else {
        Board::startpos()
    };
    if SI5 {
        if board.is_chess960() != effective_960 {
            return Err(Error::InvalidStart);
        }
    } else if board.is_chess960() {
        return Err(Error::UnsupportedVariant);
    }
    let lists = if fen.is_some() {
        PieceLists::from_board(&board)?
    } else {
        PieceLists::standard()
    };
    let mut current = State {
        board,
        lists,
        ply: 0,
    };
    let mut parent_state = current;
    let mut parent_valid = false;
    emit!(Event::Start {
        flags,
        board: &current.board,
    });
    loop {
        if CHECK && c.pos >= next_check {
            if stop() {
                return Err(Error::Cancelled);
            }
            next_check = c.pos.saturating_add(64);
        }
        let byte = c.byte().map_err(|_| Error::MissingEnd)?;
        match byte {
            11 => emit!(Event::Nag(c.byte()?)),
            12 => emit!(Event::CommentMark),
            13 => {
                if !parent_valid {
                    return Err(Error::InvalidVariation);
                }
                let p = parent_state;
                if scratch.stack.len() >= 1024 {
                    return Err(Error::ResourceLimit);
                }
                scratch
                    .stack
                    .try_reserve(1)
                    .map_err(|_| Error::ResourceLimit)?;
                scratch.stack.push(Frame {
                    current,
                    parent: Some(p),
                });
                current = p;
                // No alternative of a nonexistent first move in this line.
                parent_valid = false;
                emit!(Event::VariationStart {
                    board: &current.board,
                    ply: current.ply,
                });
            }
            14 => {
                let frame = scratch.stack.pop().ok_or(Error::InvalidVariation)?;
                emit!(Event::VariationEnd {
                    board: &current.board,
                    ply: current.ply,
                });
                current = frame.current;
                if let Some(p) = frame.parent {
                    parent_state = p;
                    parent_valid = true;
                } else {
                    parent_valid = false;
                }
            }
            15 => {
                if !scratch.stack.is_empty() {
                    return Err(Error::InvalidVariation);
                }
                emit!(Event::CommentBytes {
                    bytes: c.take(c.remaining())?,
                    board: &current.board,
                    ply: current.ply,
                });
                if CHECK && stop() {
                    return Err(Error::Cancelled);
                }
                return Ok(());
            }
            _ => {
                let side = current.board.turn();
                let ci = color_index(side);
                let decoded = decode_move(&current.board, &current.lists, byte, &mut c)?;
                let word = decoded.word();
                let before_snapshot = if BEFORE { Some(current.board) } else { None };
                // Retain the parent state only when the move's annotation
                // suffix actually leads to a variation token (`13`).
                if c.followed_by_variation() {
                    parent_state = current;
                    parent_valid = true;
                } else {
                    parent_valid = false;
                }
                let event = if CACHES {
                    let (direct_capture, direct_cap_piece) = match decoded {
                        DecodedMove::Normal { to, .. } => {
                            let them = side.other();
                            let mask = 1u64 << to.index();
                            if (current.board.occ_color(them) & mask) != 0 {
                                if (current.board.piece_bb(them, Role::King) & mask) != 0 {
                                    return Err(Error::InvalidMove);
                                }
                                let cap = if FACTS {
                                    Some(current.board.piece_at(to).ok_or(Error::InvalidMove)?)
                                } else {
                                    None
                                };
                                (true, cap)
                            } else {
                                (false, None)
                            }
                        }
                        _ => (false, None),
                    };
                    current
                        .board
                        .play_checkered(word)
                        .map_err(|_| Error::InvalidMove)?;
                    current.lists.apply_decoded(ci, &decoded, direct_capture)?;
                    if FACTS {
                        decoded.to_event(side, direct_cap_piece)
                    } else {
                        MoveEvent {
                            side,
                            encoded: word,
                            action: MoveAction::Null,
                        }
                    }
                } else {
                    let event = current
                        .board
                        .play_fast_event_independent(word)
                        .map_err(|_| Error::InvalidMove)?;
                    let captured_sq = match event.action {
                        MoveAction::Piece {
                            captured: Some(cap),
                            ..
                        } => Some(cap.square),
                        _ => None,
                    };
                    current.lists.apply_decoded_sq(ci, &decoded, captured_sq)?;
                    event
                };
                current.ply = current.ply.checked_add(1).ok_or(Error::ResourceLimit)?;
                let before_ref = before_snapshot.as_ref().unwrap_or(&current.board);
                emit!(Event::Move {
                    word,
                    ply: current.ply,
                    depth: scratch.stack.len(),
                    board: &current.board,
                    before: before_ref,
                    facts: event,
                });
            }
        }
    }
}

/// Encode one canonical move using the current SCID physical piece slots.
/// Opcode geometry is adapted from Brett; the only chess authority is
/// GigaChess MoveEvent and the validated Board96 replay.
fn encode_word(lists: &PieceLists, facts: MoveEvent, out: &mut Vec<u8>) -> Result<()> {
    let MoveAction::Piece {
        mover,
        from,
        to,
        resulting_role,
        castle_rook,
        ..
    } = facts.action
    else {
        out.push(0);
        return Ok(());
    };
    let slot = lists.slot(color_index(facts.side), from)? as u8;
    let df = i32::from(to.file()) - i32::from(from.file());
    let dr = i32::from(to.rank()) - i32::from(from.rank());
    let delta = (to.index() as i32) - (from.index() as i32);
    let mut extension = None;
    let code = if let Some(rook) = castle_rook {
        if slot != 0 {
            return Err(Error::InvalidMove);
        }
        if rook.from.file() > from.file() {
            10
        } else {
            9
        }
    } else {
        match mover.role {
            Role::Pawn => {
                let step = delta * if facts.side == Color::White { 1 } else { -1 };
                if step == 16 {
                    15
                } else {
                    let base = match step {
                        7 => 0,
                        8 => 1,
                        9 => 2,
                        _ => return Err(Error::InvalidMove),
                    };
                    base + match resulting_role {
                        Role::Pawn => 0,
                        Role::Queen => 3,
                        Role::Rook => 6,
                        Role::Bishop => 9,
                        Role::Knight => 12,
                        _ => return Err(Error::InvalidMove),
                    }
                }
            }
            Role::Knight => {
                [-17, -15, -10, -6, 6, 10, 15, 17]
                    .iter()
                    .position(|&d| d == delta)
                    .ok_or(Error::InvalidMove)? as u8
                    + 1
            }
            Role::King => {
                [-9, -8, -7, -1, 1, 7, 8, 9]
                    .iter()
                    .position(|&d| d == delta)
                    .ok_or(Error::InvalidMove)? as u8
                    + 1
            }
            Role::Bishop => to.file() + if df * dr < 0 { 8 } else { 0 },
            Role::Rook | Role::Queen => {
                if dr == 0 {
                    to.file()
                } else if df == 0 {
                    8 + to.rank()
                } else if mover.role == Role::Queen {
                    extension = Some(64 + (to.index() as u8));
                    from.file()
                } else {
                    return Err(Error::InvalidMove);
                }
            }
        }
    };
    out.push(slot << 4 | code);
    if let Some(byte) = extension {
        out.push(byte);
    }
    Ok(())
}

/// Diagnostic re-encoding of a physical SI4 record from decoded canonical
/// moves. Raw tags/start prefix are retained exactly. Only sparse comment
/// layout is accepted here; this is not a logical database creation API.
pub(crate) fn rewrite_sparse_record(
    bytes: &[u8],
    scratch: &mut AnnotationScratch,
    out: &mut Vec<u8>,
) -> Result<()> {
    out.clear();
    out.try_reserve(bytes.len())
        .map_err(|_| Error::ResourceLimit)?;
    let mut c = Cursor { bytes, pos: 0 };
    loop {
        let n = c.byte()?;
        if n == 0 {
            break;
        }
        if n <= 240 {
            c.take(n as usize)?;
        }
        let len = if n == 255 { 3 } else { c.byte()? as usize };
        c.take(len)?;
    }
    let flags = c.byte()?;
    if flags & 1 != 0 {
        c.cstring()?;
    }
    out.extend_from_slice(&bytes[..c.pos]);
    let mut current = None;
    let mut parent = None;
    let mut stack = Vec::new();
    let mut failure = None;
    let mut markers = 0;
    let mut comments = 0;
    scan_annotated(bytes, scratch, |event| {
        if failure.is_some() {
            return;
        }
        let result = (|| -> Result<()> {
            match event {
                AnnotatedEvent::Physical { event, .. } => match event {
                    Event::Start { board, .. } => {
                        current = Some(if flags & 1 != 0 {
                            PieceLists::from_board(board)?
                        } else {
                            PieceLists::standard()
                        });
                    }
                    Event::Move { facts, .. } => {
                        let lists = current.as_mut().ok_or(Error::InvalidStart)?;
                        parent = Some(*lists);
                        encode_word(lists, facts, out)?;
                        lists.apply(facts)?;
                    }
                    Event::Nag(n) => out.extend([11, n]),
                    Event::CommentMark => {
                        out.push(12);
                        markers += 1;
                    }
                    Event::VariationStart { .. } => {
                        stack.try_reserve(1).map_err(|_| Error::ResourceLimit)?;
                        stack.push((current, parent));
                        current = parent.take();
                        out.push(13);
                    }
                    Event::VariationEnd { .. } => {
                        (current, parent) = stack.pop().ok_or(Error::InvalidVariation)?;
                        out.push(14);
                    }
                    Event::CommentBytes { .. } => out.push(15),
                    Event::Tag { .. } => {}
                },
                AnnotatedEvent::Comment { bytes, .. } => {
                    comments += 1;
                    out.extend_from_slice(bytes);
                    out.push(0);
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            failure = Some(e);
        }
    })?;
    if let Some(e) = failure {
        return Err(e);
    }
    if markers != comments {
        return Err(Error::AmbiguousLegacyComments);
    }
    Ok(())
}

// Adapted from Brett src/scid.rs; retains raw rating type nibbles.
fn decode_entry(buf: &[u8], version: u16) -> Entry {
    let offset = u64::from(be_u32(&buf[0..4]));
    let len_low = u32::from(be_u16(&buf[4..6]));
    let (length, flags, mut p) = if version >= 400 {
        let len_flags = buf[6];
        let length = ((u32::from(len_flags) & 0x80) << 9) | len_low;
        let flags = ((u32::from(len_flags) & 0x3F) << 16) | u32::from(be_u16(&buf[7..9]));
        (length, flags, 9usize)
    } else {
        (len_low, u32::from(be_u16(&buf[6..8])), 8usize)
    };

    let white_black_high = u32::from(buf[p]);
    p += 1;
    let white = ((white_black_high & 0xF0) << 12) | u32::from(be_u16(&buf[p..p + 2]));
    p += 2;
    let black = ((white_black_high & 0x0F) << 16) | u32::from(be_u16(&buf[p..p + 2]));
    p += 2;

    let event_site_round_high = u32::from(buf[p]);
    p += 1;
    let event = ((event_site_round_high & 0xE0) << 11) | u32::from(be_u16(&buf[p..p + 2]));
    p += 2;
    let site = ((event_site_round_high & 0x1C) << 14) | u32::from(be_u16(&buf[p..p + 2]));
    p += 2;
    let round = ((event_site_round_high & 0x03) << 16) | u32::from(be_u16(&buf[p..p + 2]));
    p += 2;

    let var_counts = be_u16(&buf[p..p + 2]);
    p += 2;
    let result = ((var_counts >> 12) & 0x0F) as u8;

    let eco = be_u16(&buf[p..p + 2]);
    p += 2;

    let date_edate = be_u32(&buf[p..p + 4]);
    p += 4;
    let date = date_edate & 0x000F_FFFF;
    let edate_raw = date_edate >> 20;
    let event_date = decode_event_date(date, edate_raw);

    let white_elo_raw = be_u16(&buf[p..p + 2]);
    p += 2;
    let white_elo = white_elo_raw & 0x0FFF;
    let black_elo_raw = be_u16(&buf[p..p + 2]);
    let black_elo = black_elo_raw & 0x0FFF;
    p += 2;
    let final_signature = be_u32(&buf[p..p + 4]);
    p += 4;
    let reported_plies = u16::from(buf[p]) | (u16::from(buf[p + 1] & 0xc0) << 2);
    let mut home_pawn_data = [0; 9];
    home_pawn_data.copy_from_slice(&buf[p + 1..p + 10]);
    home_pawn_data[0] &= 0x3f;

    Entry {
        offset,
        length,
        flags,
        var_counts,
        white,
        black,
        event,
        site,
        round,
        date,
        event_date,
        result,
        eco,
        white_elo,
        black_elo,
        white_rating_type: (white_elo_raw >> 12) as u8,
        black_rating_type: (black_elo_raw >> 12) as u8,
        reported_plies,
        final_material: final_signature & 0x00ff_ffff,
        stored_line: (final_signature >> 24) as u8,
        home_pawn_data,
        packed_event_date: edate_raw as u16,
    }
}

/// Rebuild an SI4 index row from native decoded facts, including summary
/// and rating fields. A source-specific fact is not a portable contract.
pub(crate) fn encode_index4(e: Entry) -> Result<[u8; 47]> {
    if e.offset > u64::from(u32::MAX)
        || e.length >= 1 << 17
        || e.flags >= 1 << 22
        || e.white >= 1 << 20
        || e.black >= 1 << 20
        || e.event >= 1 << 19
        || e.site >= 1 << 19
        || e.round >= 1 << 18
        || e.date >= 1 << 20
        || e.packed_event_date >= 1 << 12
        || e.white_elo >= 1 << 12
        || e.black_elo >= 1 << 12
        || e.white_rating_type >= 16
        || e.black_rating_type >= 16
        || e.final_material >= 1 << 24
        || e.reported_plies >= 1024
        || e.home_pawn_data[0] >= 64
        || e.result != ((e.var_counts >> 12) as u8)
        || e.event_date != decode_event_date(e.date, u32::from(e.packed_event_date))
    {
        return Err(Error::InvalidIndex);
    }
    let mut row = [0u8; 47];
    row[..4].copy_from_slice(&(e.offset as u32).to_be_bytes());
    row[4..6].copy_from_slice(&(e.length as u16).to_be_bytes());
    row[6] = ((e.length >> 9) as u8 & 0x80) | (e.flags >> 16) as u8;
    row[7..9].copy_from_slice(&(e.flags as u16).to_be_bytes());
    row[9] = ((e.white >> 16) as u8) << 4 | (e.black >> 16) as u8;
    row[10..12].copy_from_slice(&(e.white as u16).to_be_bytes());
    row[12..14].copy_from_slice(&(e.black as u16).to_be_bytes());
    row[14] = ((e.event >> 16) as u8) << 5 | ((e.site >> 16) as u8) << 2 | (e.round >> 16) as u8;
    row[15..17].copy_from_slice(&(e.event as u16).to_be_bytes());
    row[17..19].copy_from_slice(&(e.site as u16).to_be_bytes());
    row[19..21].copy_from_slice(&(e.round as u16).to_be_bytes());
    row[21..23].copy_from_slice(&e.var_counts.to_be_bytes());
    row[23..25].copy_from_slice(&e.eco.to_be_bytes());
    row[25..29].copy_from_slice(&(e.date | (u32::from(e.packed_event_date) << 20)).to_be_bytes());
    row[29..31]
        .copy_from_slice(&(e.white_elo | (u16::from(e.white_rating_type) << 12)).to_be_bytes());
    row[31..33]
        .copy_from_slice(&(e.black_elo | (u16::from(e.black_rating_type) << 12)).to_be_bytes());
    row[33..37]
        .copy_from_slice(&(e.final_material | (u32::from(e.stored_line) << 24)).to_be_bytes());
    row[37] = e.reported_plies as u8;
    row[38..47].copy_from_slice(&e.home_pawn_data);
    row[38] |= ((e.reported_plies >> 8) as u8) << 6;
    Ok(row)
}

/// Construct a new namebase from borrowed native names and fresh frequency
/// counts. Keep source IDs, avoid decoding/re-encoding text. The historical
/// comparator uses unsigned leading byte and signed remaining bytes.
pub(crate) fn rebuild_names4(names: &Names, index: &Index<'_>, out: &mut Vec<u8>) -> Result<()> {
    let mut freq: [Vec<u32>; 4] = std::array::from_fn(|_| Vec::new());
    for (kind, table) in names.tables.iter().enumerate() {
        let n = table.spans.len();
        if n > [1 << 20, 1 << 19, 1 << 19, 1 << 18][kind] {
            return Err(Error::InvalidName);
        }
        freq[kind]
            .try_reserve_exact(n)
            .map_err(|_| Error::ResourceLimit)?;
        freq[kind].resize(n, 0);
    }
    for id in 0..index.len() {
        let row = index.view(id).ok_or(Error::InvalidIndex)?;
        for (kind, name) in [0, 0, 1, 2, 3].into_iter().zip(row.name_ids()) {
            let f = freq[kind]
                .get_mut(name as usize)
                .ok_or(Error::InvalidName)?;
            *f = f
                .checked_add(1)
                .filter(|v| *v <= 0xffffff)
                .ok_or(Error::ResourceLimit)?;
        }
    }
    encode_names4(names, &freq, out)
}
fn encode_names4(names: &Names, freq: &[Vec<u32>; 4], out: &mut Vec<u8>) -> Result<()> {
    for (kind, table) in names.tables.iter().enumerate() {
        if table.spans.len() != freq[kind].len()
            || table.spans.len() >= [1 << 20, 1 << 19, 1 << 19, 1 << 18][kind]
            || freq[kind].iter().any(|&v| v > 0xffffff)
        {
            return Err(Error::ResourceLimit);
        }
    }
    fn put(out: &mut Vec<u8>, n: u32, width: usize) {
        out.extend_from_slice(&n.to_be_bytes()[4 - width..]);
    }
    fn cmp(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
        a.first()
            .copied()
            .unwrap_or(0)
            .cmp(&b.first().copied().unwrap_or(0))
            .then_with(|| {
                a.iter()
                    .skip(1)
                    .map(|b| *b as i8)
                    .chain([0])
                    .cmp(b.iter().skip(1).map(|b| *b as i8).chain([0]))
            })
    }
    out.clear();
    out.extend_from_slice(b"Scid.sn\0");
    out.extend([0; 4]);
    for table in &names.tables {
        put(out, table.spans.len() as u32, 3);
    }
    let maxima = freq
        .each_ref()
        .map(|f| f.iter().copied().max().unwrap_or(0));
    for max in maxima {
        put(out, max, 3);
    }
    for (kind, table) in names.tables.iter().enumerate() {
        let count = table.spans.len();
        let iw = if count >= 65536 { 3 } else { 2 };
        let fw = if maxima[kind] >= 65536 {
            3
        } else if maxima[kind] >= 256 {
            2
        } else {
            1
        };
        let mut ids = Vec::new();
        ids.try_reserve_exact(count)
            .map_err(|_| Error::ResourceLimit)?;
        ids.extend(0..count as u32);
        ids.sort_unstable_by(|&a, &b| {
            cmp(
                names.get(kind, a).unwrap_or_default(),
                names.get(kind, b).unwrap_or_default(),
            )
        });
        let mut previous = None;
        for id in ids {
            let n = names.get(kind, id).ok_or(Error::InvalidName)?;
            if n.contains(&0) || n.len() > 255 {
                return Err(Error::InvalidName);
            }
            put(out, id, iw);
            put(out, freq[kind][id as usize], fw);
            out.push(n.len() as u8);
            let prefix = if let Some(prev) = previous {
                if cmp(prev, n) != std::cmp::Ordering::Less {
                    return Err(Error::InvalidName);
                }
                let prefix = prev.iter().zip(n).take_while(|(a, b)| a == b).count();
                out.push(prefix as u8);
                prefix
            } else {
                0
            };
            out.extend_from_slice(&n[prefix..]);
            previous = Some(n);
        }
    }
    Ok(())
}

fn decode_event_date(date: u32, packed: u32) -> u32 {
    let eyear = (packed >> 9) & 0x07;
    if eyear == 0 {
        return 0;
    }
    let year = date >> 9;
    let mut year = year + eyear;
    year = year.saturating_sub(4);
    (year << 9) | (packed & 0x01E0) | (packed & 0x1F)
}

fn be_u16(bytes: &[u8]) -> u16 {
    u16::from_be_bytes([bytes[0], bytes[1]])
}

fn be_u24(bytes: &[u8]) -> u32 {
    (u32::from(bytes[0]) << 16) | (u32::from(bytes[1]) << 8) | u32::from(bytes[2])
}

fn be_u32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variation_retention_hint_consumes_nag_payloads_and_comments() {
        for (bytes, expected) in [
            (&[13][..], true),
            (&[11, 13, 12, 13][..], true),
            (&[11, 13, 12, 15][..], false),
            (&[12, 12, 13][..], true),
            (&[11][..], false),
            (&[14, 13][..], false),
            (&[15, 13][..], false),
            (&[][..], false),
        ] {
            assert_eq!(Cursor { bytes, pos: 0 }.followed_by_variation(), expected);
        }
    }
    fn record(moves: &[u8]) -> Vec<u8> {
        let mut out = vec![0, 0];
        out.extend_from_slice(moves);
        out
    }
    fn setup(fen: &str, moves: &[u8]) -> Vec<u8> {
        let mut out = vec![0, 1];
        out.extend_from_slice(fen.as_bytes());
        out.push(0);
        out.extend_from_slice(moves);
        out
    }
    fn words(bytes: &[u8], scratch: &mut Scratch) -> Result<Vec<(Move, u32, usize)>> {
        let mut out = Vec::new();
        scan(bytes, scratch, |event| {
            if let Event::Move {
                word, ply, depth, ..
            } = event
            {
                out.push((word, ply, depth));
            }
        })?;
        Ok(out)
    }
    fn mv(from: &str, to: &str, promotion: Option<Role>) -> Move {
        Move::new(
            Square::from_alg(from).unwrap(),
            Square::from_alg(to).unwrap(),
            promotion,
        )
    }

    #[test]
    fn board96_moves2_and_mainline() {
        assert_eq!(std::mem::size_of::<Board>(), 96);
        assert_eq!(std::mem::size_of::<Move>(), 2);
        let mut scratch = Scratch::default();
        let bytes = record(&[0xcf, 0xcf, 0x67, 0x22, 15]);
        assert_eq!(
            words(&bytes, &mut scratch).unwrap(),
            vec![
                (mv("e2", "e4", None), 1, 0),
                (mv("e7", "e5", None), 2, 0),
                (mv("g1", "f3", None), 3, 0),
                (mv("b8", "c6", None), 4, 0),
            ]
        );
        assert_eq!(scratch.stack.capacity(), 0);
    }
    #[test]
    fn sibling_and_nested_variations_restore_state() {
        let mut scratch = Scratch::default();
        let bytes = record(&[
            0xcf, 13, 0xbf, 0xbf, 13, 0xcf, 14, 14, 13, 0xaf, 14, 0xcf, 15,
        ]);
        assert_eq!(
            words(&bytes, &mut scratch).unwrap(),
            vec![
                (mv("e2", "e4", None), 1, 0),
                (mv("d2", "d4", None), 1, 1),
                (mv("d7", "d5", None), 2, 1),
                (mv("e7", "e5", None), 2, 2),
                (mv("c2", "c4", None), 1, 1),
                (mv("e7", "e5", None), 2, 0),
            ]
        );
        let capacity = scratch.stack.capacity();
        assert!(capacity >= 2);
        assert!(scratch.stack.is_empty());
        words(&bytes, &mut scratch).unwrap();
        assert_eq!(scratch.stack.capacity(), capacity);
    }
    #[test]
    fn en_passant_and_capture_slot_compaction() {
        let bytes = record(&[0xcf, 0x81, 0xc1, 0xbf, 0xc0, 0xb1, 15]);
        // Black's d-pawn was captured en passant; the h-pawn now owns slot 11.
        let mut scratch = Scratch::default();
        assert_eq!(
            words(&bytes, &mut scratch).unwrap(),
            vec![
                (mv("e2", "e4", None), 1, 0),
                (mv("a7", "a6", None), 2, 0),
                (mv("e4", "e5", None), 3, 0),
                (mv("d7", "d5", None), 4, 0),
                (mv("e5", "d6", None), 5, 0),
                (mv("h7", "h6", None), 6, 0),
            ]
        );
    }
    #[test]
    fn castling_is_canonical_king_to_rook() {
        let bytes = setup("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", &[10, 9, 15]);
        let mut scratch = Scratch::default();
        assert_eq!(
            words(&bytes, &mut scratch).unwrap(),
            vec![(mv("e1", "h1", None), 1, 0), (mv("e8", "a8", None), 2, 0),]
        );
    }
    #[test]
    fn all_promotions_and_null() {
        let mut scratch = Scratch::default();
        for (code, role) in [
            (4, Role::Queen),
            (7, Role::Rook),
            (10, Role::Bishop),
            (13, Role::Knight),
        ] {
            let bytes = setup("7k/P7/8/8/8/8/8/7K w - - 0 1", &[0x10 | code, 15]);
            assert_eq!(
                words(&bytes, &mut scratch).unwrap(),
                vec![(mv("a7", "a8", Some(role)), 1, 0)]
            );
        }
        assert_eq!(
            words(&record(&[0, 0, 15]), &mut scratch).unwrap(),
            vec![(Move::NULL, 1, 0), (Move::NULL, 2, 0)]
        );
    }
    #[test]
    fn tags_and_annotations_are_borrowed_and_not_normalized() {
        let bytes = [
            3, b'F', b'o', b'o', 2, 0xff, 0x80, 241, 1, b'x', 0, 0, 0xcf, 11, 1, 12, 15, b'a', 0,
        ];
        let mut seen = 0;
        scan(&bytes, &mut Scratch::default(), |e| match e {
            Event::Tag {
                code: 3,
                name: Some(b"Foo"),
                value: &[0xff, 0x80],
            } => seen |= 1,
            Event::Tag {
                code: 241,
                name: None,
                value: b"x",
            } => seen |= 2,
            Event::Nag(1) => seen |= 4,
            Event::CommentMark => seen |= 8,
            Event::CommentBytes { bytes: b"a\0", .. } => seen |= 16,
            _ => {}
        })
        .unwrap();
        assert_eq!(seen, 31);
    }
    #[test]
    fn invalid_streams_are_errors() {
        let mut scratch = Scratch::default();
        for bytes in [
            &[][..],
            &[0],
            &[0, 0],
            &[0, 0, 11],
            &[0, 0, 13, 15],
            &[0, 0, 14, 15],
            &[0, 0, 0xcf, 13, 15],
            &[0, 0, 0x60, 15],
            &[0, 0, 0x33],
            &[0, 0, 0xf0, 15],
        ] {
            assert!(scan(bytes, &mut scratch, |_| {}).is_err(), "{bytes:?}");
        }
        // Exhaust all single-token inputs and all truncated prefixes.
        for token in 0..=255 {
            let _ = scan(&[0, 0, token, 15], &mut scratch, |_| {});
        }
    }
    #[test]
    fn index_views_and_checked_record_ranges() {
        for (version, header, width) in [(300u16, 128, 46), (399, 128, 46), (400, 182, 47)] {
            let mut bytes = vec![0; header + width];
            bytes[..8].copy_from_slice(b"Scid.si\0");
            bytes[8..10].copy_from_slice(&version.to_be_bytes());
            bytes[16] = 1;
            bytes[header + 3] = 2;
            bytes[header + 5] = 3;
            let view = Index::parse(&bytes).unwrap();
            assert_eq!(view.version(), version);
            assert_eq!(view.len(), 1);
            assert_eq!(
                view.raw_entry(0).unwrap().as_ptr(),
                bytes[header..].as_ptr()
            );
            assert_eq!(view.record(0, b"abcdefgh").unwrap(), b"cde");
            assert_eq!(view.record(0, b"abcd"), Err(Error::InvalidIndex));
            assert!(view.entry(usize::MAX).is_none());
            assert!(Index::parse(&bytes[..bytes.len() - 1]).is_err());
            bytes.push(0);
            assert_eq!(Index::parse(&bytes).err(), Some(Error::InvalidIndex));
        }
    }
    #[test]
    fn version_envelope_is_explicit() {
        for version in [0u16, 299, 401, 500, u16::MAX] {
            let mut bytes = vec![0; 182];
            bytes[..8].copy_from_slice(b"Scid.si\0");
            bytes[8..10].copy_from_slice(&version.to_be_bytes());
            assert_eq!(Index::parse(&bytes).err(), Some(Error::UnsupportedVersion));
        }
    }
    #[test]
    fn front_coding_preserves_byte_identity_and_checks_ids() {
        let mut bytes = vec![0; 36];
        bytes[..8].copy_from_slice(b"Scid.sn\0");
        bytes[14] = 2;
        bytes[26] = 1;
        // Sorted by bytes, with reversed native IDs.
        bytes.extend_from_slice(&[0, 1, 1, 3, b'A', 0xff, b'a', 0, 0, 1, 3, 2, b'b']);
        let names = Names::parse(&bytes).unwrap();
        assert_eq!(names.get(0, 0), Some(&b"A\xffb"[..]));
        assert_eq!(names.get(0, 1), Some(&b"A\xffa"[..]));
        assert!(names.get(0, 2).is_none());
        for end in 0..bytes.len() {
            assert!(Names::parse(&bytes[..end]).is_err());
        }
        bytes[44] = 1; // duplicate second ID
        assert!(Names::parse(&bytes).is_err());
    }
}

#[cfg(test)]
mod external_fixture {
    use super::*;
    #[test]
    #[ignore = "requires explicitly supplied local SCID fixture"]
    fn scan_native_fixture() {
        let stem = std::path::PathBuf::from(
            std::env::var_os("SCIDVAULT_LOCAL_FIXTURE")
                .expect("set SCIDVAULT_LOCAL_FIXTURE to the index path"),
        );
        let idx = std::fs::read(&stem).unwrap();
        let index = Index::parse(&idx).unwrap();
        let suffix = if index.version() == 400 { "4" } else { "3" };
        let names = std::fs::read(stem.with_extension(format!("sn{suffix}"))).unwrap();
        let names = Names::parse(&names).unwrap();
        let data = std::fs::read(stem.with_extension(format!("sg{suffix}"))).unwrap();
        let mut scratch = Scratch::default();
        let mut moves = 0u64;
        let mut branches = 0u64;
        let mut empty = 0u64;
        let mut errors = Vec::new();
        for id in 0..index.len() {
            let e = index.entry(id).unwrap();
            for (kind, name_id) in [
                (0, e.white),
                (0, e.black),
                (1, e.event),
                (2, e.site),
                (3, e.round),
            ] {
                if names.get(kind, name_id).is_none() {
                    errors.push((id, Error::InvalidName));
                }
            }
            match index.record(id, &data) {
                Ok([]) => empty += 1,
                Ok(bytes) => {
                    if let Err(e) = scan(bytes, &mut scratch, |event| match event {
                        Event::Move { .. } => moves += 1,
                        Event::VariationStart { .. } => branches += 1,
                        _ => {}
                    }) {
                        errors.push((id, e));
                    }
                }
                Err(e) => errors.push((id, e)),
            }
        }
        println!(
            "version={} records={} moves={} variations={} empty={} errors={}",
            index.version(),
            index.len(),
            moves,
            branches,
            empty,
            errors.len()
        );
        assert!(
            errors.is_empty(),
            "local diagnostic (numeric slots only): {:?}",
            &errors[..errors.len().min(20)]
        );
    }
}

#[cfg(test)]
mod native_metadata_tests {
    use super::*;
    #[test]
    fn index_tail_is_preserved_for_each_legacy_layout() {
        for (version, width) in [(300, 46), (400, 47)] {
            let mut raw = vec![0u8; width];
            let tail = width - 14;
            raw[tail..tail + 4].copy_from_slice(&[0x7b, 0x12, 0x34, 0x56]);
            raw[tail + 4] = 0x34;
            raw[tail + 5..].copy_from_slice(&[0x92, 1, 2, 3, 4, 5, 6, 7, 8]);
            let e = decode_entry(&raw, version);
            assert_eq!(e.final_material, 0x123456);
            assert_eq!(e.stored_line, 0x7b);
            assert_eq!(e.reported_plies, 0x234);
            assert_eq!(e.home_pawn_data, [0x12, 1, 2, 3, 4, 5, 6, 7, 8]);
        }
    }
}

#[cfg(test)]
mod selected_index_tests {
    use super::*;
    #[test]
    fn selected_fields_match_full_decoded_entry() {
        let mut rng = 0x9e3779b9u32;
        for (version, width) in [(300u16, 46), (400, 47)] {
            for _ in 0..4096 {
                let mut raw = [0u8; 47];
                for b in &mut raw[..width] {
                    rng ^= rng << 13;
                    rng ^= rng >> 17;
                    rng ^= rng << 5;
                    *b = rng as u8;
                }
                let r = IndexRecord {
                    bytes: &raw[..width],
                    version,
                };
                let e = r.decode();
                assert_eq!(r.location(), (e.offset, e.length));
                assert_eq!(r.flags(), e.flags);
                assert_eq!(
                    r.rating_words(),
                    (
                        (u16::from(e.white_rating_type) << 12) | e.white_elo,
                        (u16::from(e.black_rating_type) << 12) | e.black_elo
                    )
                );
                assert_eq!(r.score(), e.result);
                assert_eq!(r.eco(), e.eco);
                assert_eq!(r.dates(), (e.date, e.event_date));
                assert_eq!(r.reported_plies(), e.reported_plies);
                assert_eq!(r.name_ids(), [e.white, e.black, e.event, e.site, e.round]);
            }
        }
    }
}

#[cfg(test)]
mod annotation_tests {
    use super::*;
    fn comments(bytes: &[u8], scratch: &mut AnnotationScratch) -> Result<Vec<(u32, Vec<u8>)>> {
        let mut got = Vec::new();
        scan_annotated(bytes, scratch, |e| {
            if let AnnotatedEvent::Comment { target, bytes } = e {
                got.push((target.0, bytes.to_vec()))
            }
        })?;
        Ok(got)
    }
    #[test]
    fn sparse_root_move_nested_and_sibling_annotations() {
        let mut bytes = vec![
            0, 0, 12, 0xcf, 11, 220, 12, 13, 12, 0xbf, 12, 0xbf, 13, 12, 0xcf, 12, 14, 14, 13, 12,
            0xaf, 12, 14, 0xcf, 12, 15,
        ];
        let expected = [
            b"root".as_slice(),
            b"e4",
            b"before d4",
            b"d4",
            b"nested start",
            b"e5",
            b"sibling start",
            b"c4",
            b"main e5",
        ];
        for text in expected {
            bytes.extend(text);
            bytes.push(0);
        }
        let mut scratch = AnnotationScratch::default();
        let got = comments(&bytes, &mut scratch).unwrap();
        assert_eq!(
            got.iter().map(|x| x.0).collect::<Vec<_>>(),
            [0, 1, 2, 3, 5, 6, 7, 8, 9]
        );
        assert_eq!(
            got.iter().map(|x| x.1.as_slice()).collect::<Vec<_>>(),
            expected
        );
        let cap = scratch.marks.capacity();
        assert_eq!(comments(&bytes, &mut scratch).unwrap(), got);
        assert_eq!(scratch.marks.capacity(), cap);
    }
    #[test]
    fn dense_and_hybrid_linear_comments_preserve_raw_bytes() {
        let mut scratch = AnnotationScratch::default();
        assert_eq!(
            comments(b"\0\0\xcf\xcf\x0froot\0\0\xff\0", &mut scratch).unwrap(),
            vec![(0, b"root".to_vec()), (1, vec![]), (2, vec![255])]
        );
        assert_eq!(
            comments(b"\0\0\xcf\x0c\xcf\x0fmarked\0next\0", &mut scratch).unwrap(),
            vec![(1, b"marked".to_vec()), (2, b"next".to_vec())]
        );
    }
    #[test]
    fn rejects_missing_unterminated_extra_and_ambiguous_comments() {
        let mut scratch = AnnotationScratch::default();
        for bytes in [
            b"\0\0\x0c\x0f".as_slice(),
            b"\0\0\x0c\x0fx",
            b"\0\0\x0fa\0b\0",
            b"\0\0\x0c\x0c\x0fa\0b\0",
        ] {
            assert!(comments(bytes, &mut scratch).is_err());
        }
        assert_eq!(
            comments(b"\0\0\xcf\x0d\xbf\x0e\x0froot\0", &mut scratch),
            Err(Error::AmbiguousLegacyComments)
        );
    }
}

#[cfg(test)]
mod encoder_tests {
    use super::*;
    #[test]
    fn reencode_canonical_moves_and_sparse_annotations() {
        let mut scratch = AnnotationScratch::default();
        let mut output = Vec::new();
        let cases = [
            vec![0, 0, 0xcf, 0xcf, 0x67, 0x22, 15],
            vec![
                0, 0, 12, 0xcf, 11, 220, 12, 13, 12, 0xbf, 14, 0xcf, 15, b'a', 0, b'b', 0, b'c', 0,
            ],
            vec![0, 0, 0xcf, 0x81, 0xc1, 0xbf, 0xc0, 0xb1, 15],
            vec![0, 0, 0, 0, 15],
        ];
        for bytes in cases {
            rewrite_sparse_record(&bytes, &mut scratch, &mut output).unwrap();
            assert_eq!(bytes, output);
        }
        for (fen, moves) in [
            ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", vec![10, 9, 15]),
            ("7k/P7/8/8/8/8/8/7K w - - 0 1", vec![0x1d, 15]),
        ] {
            let mut bytes = vec![0, 1];
            bytes.extend(fen.as_bytes());
            bytes.push(0);
            bytes.extend(moves);
            rewrite_sparse_record(&bytes, &mut scratch, &mut output).unwrap();
            assert_eq!(bytes, output);
        }
    }
}

#[cfg(test)]
mod index_encoder_tests {
    use super::*;
    #[test]
    fn all_index_fields_roundtrip() {
        let mut rng = 0x8f6a3a11u32;
        for _ in 0..8192 {
            let mut raw = [0u8; 47];
            for b in &mut raw {
                rng ^= rng << 13;
                rng ^= rng >> 17;
                rng ^= rng << 5;
                *b = rng as u8;
            }
            raw[6] &= 0xbf; // Reserved physical bit is not a logical index fact.
            let e = decode_entry(&raw, 400);
            assert_eq!(encode_index4(e).unwrap(), raw);
        }
    }
}

#[cfg(test)]
mod si5_castle_research_tests {
    use super::*;
    #[test]
    fn producer_preserves_chess960_tag_on_standard_geometry() {
        let raw = include_bytes!("../scripts/scid5/fixtures/geometry-48130628491/geometry.sg5");
        let index = include_bytes!("../scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        for id in [28usize, 34, 84, 90] {
            let row = &index[id * 56..(id + 1) * 56];
            let word = |i: usize| u32::from_le_bytes(row[i * 4..i * 4 + 4].try_into().unwrap());
            assert_eq!(word(4) >> 31, 0);
            let offset = ((u64::from(word(8) & 0x7fff) << 32) | u64::from(word(9))) as usize;
            let body = &raw[offset..offset + (word(8) >> 15) as usize];
            let mut moves = 0;
            scan_with_variant::<true>(body, &mut Scratch::default(), false, |event| match event {
                Event::Start { board, .. } => assert!(board.is_chess960()),
                Event::Move { board, .. } => {
                    assert!(board.is_chess960());
                    moves += 1;
                }
                _ => {}
            })
            .unwrap();
            assert_eq!(moves, 3);
        }
        // An explicit standard declaration may not contradict a set bit.
        let mut conflicting = b"\x07Variant\x08Standard\x00\x01".to_vec();
        conflicting.extend_from_slice(b"3k4/8/8/8/8/8/8/R3K3 w Q - 0 1\x00\x0f");
        assert!(matches!(
            scan_with_variant::<true>(&conflicting, &mut Scratch::default(), true, |_| {}),
            Err(Error::InvalidStart)
        ));
        // Nor may a cleared bit be used to reinterpret nonstandard castling.
        let mut conflicting = b"\x07Variant\x08Chess960\x00\x01".to_vec();
        conflicting.extend_from_slice(b"4k3/8/8/8/8/8/8/KR6 w K - 0 1\x00\x0f");
        assert!(matches!(
            scan_with_variant::<true>(&conflicting, &mut Scratch::default(), false, |_| {}),
            Err(Error::InvalidStart)
        ));
    }
    #[test]
    fn chess960_castle_slot_geometry() {
        // Stationary king, stationary rook, swapped king/rook, and ordinary
        // displacement on both wings. Each position is independently checked
        // by GigaChess; re-encoding and slot identity must agree after castle.
        let mut checked = 0;
        for king in 0..8u8 {
            for rook in 0..8u8 {
                if king == rook {
                    continue;
                }
                let mut rank = String::new();
                let mut empty = 0;
                for f in 0..8 {
                    if f == king || f == rook {
                        if empty > 0 {
                            rank.push(char::from(b'0' + empty));
                            empty = 0;
                        }
                        rank.push(if f == king { 'K' } else { 'R' });
                    } else {
                        empty += 1;
                    }
                }
                if empty > 0 {
                    rank.push(char::from(b'0' + empty));
                }
                let fen = format!("4k3/8/8/8/8/8/8/{rank} w {} - 0 1", char::from(b'A' + rook));
                let Ok(mut board) =
                    gigachess::fen::parse_fen_with_variant(&fen, gigachess::Variant::Chess960)
                else {
                    continue;
                };
                let mut slots = PieceLists::from_board(&board).unwrap();
                let mv = Move::quiet(Square::new(king), Square::new(rook));
                let Some(facts) = MoveEvent::legal(&board, mv) else {
                    continue;
                };
                let mut encoded = vec![];
                encode_word(&slots, facts, &mut encoded).unwrap();
                assert_eq!(encoded, [if rook > king { 10 } else { 9 }]);
                board.play(mv).unwrap();
                slots.apply(facts).unwrap();
                for role in [Role::King, Role::Rook] {
                    let sq = Square::new(board.piece_bb(Color::White, role).trailing_zeros() as u8);
                    let slot = slots.slot(0, sq).unwrap();
                    assert_eq!(slots.get(0, slot).unwrap(), sq);
                    if role == Role::King {
                        assert_eq!(slot, 0);
                    }
                }
                let mut body = vec![0, 1];
                body.extend(fen.as_bytes());
                body.push(0);
                body.extend(encoded);
                body.push(15);
                let mut got = 0;
                scan_with_variant::<true>(&body, &mut Scratch::default(), true, |e| {
                    if let Event::Move {
                        word,
                        board: actual,
                        ..
                    } = e
                    {
                        assert_eq!(word, mv);
                        assert_eq!(*actual, board);
                        got += 1;
                    }
                })
                .unwrap();
                assert_eq!(got, 1);
                checked += 1;
            }
        }
        assert!(checked >= 30, "only {checked} legal geometries");
        eprintln!("Chess960 legal castle geometries checked: {checked}");
    }
}

#[cfg(test)]
mod name_budget_tests {
    use super::*;
    #[test]
    fn front_coded_expansion_obeys_retained_budget() {
        let mut raw = vec![0u8; 36];
        raw[..8].copy_from_slice(b"Scid.sn\0");
        raw[14] = 32;
        raw[26] = 1;
        for i in 0..32u16 {
            raw.extend(i.to_be_bytes());
            raw.push(1);
            raw.push(255);
            if i == 0 {
                raw.extend([b'a'; 254]);
            } else {
                raw.push(254);
            }
            raw.push(b'A' + (i % 26) as u8);
        }
        assert!(raw.len() < 1024);
        assert!(matches!(
            Names::parse_bounded(&raw, 1024),
            Err(Error::ResourceLimit)
        ));
        let n = Names::parse_bounded(&raw, 16 << 10).unwrap();
        assert_eq!(n.count(0), 32);
        assert_eq!(n.get(0, 31).unwrap().len(), 255);
        assert!(n.retained_bytes() <= 16 << 10);
    }
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;
    #[test]
    fn cancellation_interrupts_long_physical_record_and_reuses_scratch() {
        use std::cell::Cell;
        // Many legal alternating null moves, followed by invalid data.
        // Cancellation must interrupt decoding, not merely suppress output.
        let mut body = vec![0; 8192];
        body.push(14);
        let calls = Cell::new(0);
        let seen = Cell::new(0);
        let mut scratch = Scratch::default();
        let stop = || {
            calls.set(calls.get() + 1);
            calls.get() >= 4
        };
        assert_eq!(
            scan_cancelable(&body, &mut scratch, Some(&stop), |_| seen
                .set(seen.get() + 1)),
            Err(Error::Cancelled)
        );
        assert!(seen.get() < 256);
        assert!(scan(&body, &mut scratch, |_| {}).is_err());
        assert_eq!(scan(&[0, 0, 15], &mut scratch, |_| {}), Ok(()));
        calls.set(0);
        let mut scratch = AnnotationScratch::default();
        assert_eq!(
            scan_annotated_cancelable(&body, &mut scratch, Some(&stop), |_| {}),
            Err(Error::Cancelled)
        );
        assert_eq!(scan_annotated(&[0, 0, 15], &mut scratch, |_| {}), Ok(()));
    }
}

#[path = "codec/reachability.rs"]
pub(crate) mod reachability;

#[cfg(test)]
#[path = "codec/robustness.rs"]
mod robustness;
