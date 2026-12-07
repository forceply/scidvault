// SPDX-License-Identifier: MIT
//! Internal physical codec. Adapted SCID index and move opcode facts from
//! Brett (Markus Hinterreiter and contributors), revision 61cf21fa.
//! See docs/provenance/brett-scid.md and accompanying upstream license.
use gigachess::{
    Board, Color, Move, Role, Square,
    move_event::{MoveAction, MoveEvent},
};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Error {
    Truncated,
    InvalidMagic,
    UnsupportedVersion,
    InvalidIndex,
    InvalidName,
    InvalidMove,
    InvalidVariation,
    InvalidStart,
    UnsupportedVariant,
    MissingEnd,
    ResourceLimit,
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
        // Trailing bytes are retained at the source layer; their disposition
        // must be established before format qualification.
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
    #[inline]
    pub fn name_ids(self) -> [u32; 5] {
        let p = self.base();
        let w = u32::from(self.bytes[p]);
        let h = u32::from(self.bytes[p + 5]);
        [
            ((w & 0xf0) << 12) | u32::from(be_u16(&self.bytes[p + 1..p + 3])),
            ((w & 0x0f) << 16) | u32::from(be_u16(&self.bytes[p + 3..p + 5])),
            ((h & 0xe0) << 11) | u32::from(be_u16(&self.bytes[p + 6..p + 8])),
            ((h & 0x1c) << 14) | u32::from(be_u16(&self.bytes[p + 8..p + 10])),
            ((h & 0x03) << 16) | u32::from(be_u16(&self.bytes[p + 10..p + 12])),
        ]
    }
    #[inline]
    pub fn decode(self) -> Entry {
        decode_entry(self.bytes, self.version)
    }
}

// Preserve original bytes rather than lossy UTF-8 replacement. One arena per
// category, one compact span per native identity; borrowed names on hot paths.
#[derive(Default)]
pub(crate) struct Names {
    tables: [NameTable; 4],
}
#[derive(Default)]
struct NameTable {
    arena: Vec<u8>,
    spans: Vec<Option<(u32, u8)>>,
}
impl Names {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let h = bytes.get(..36).ok_or(Error::Truncated)?;
        if &h[..8] != b"Scid.sn\0" {
            return Err(Error::InvalidMagic);
        }
        let mut c = Cursor { bytes, pos: 36 };
        let mut names = Self::default();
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
            table
                .spans
                .try_reserve_exact(count)
                .map_err(|_| Error::ResourceLimit)?;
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
                table
                    .arena
                    .try_reserve(len)
                    .map_err(|_| Error::ResourceLimit)?;
                table.arena.extend_from_slice(&previous[..len]);
                table.spans[id] = Some((offset, len as u8));
                previous_len = len;
            }
        }
        Ok(names)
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
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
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
    counts: [u8; 2],
    slots: [u8; 64],
}
fn color_index(c: Color) -> usize {
    if c == Color::White { 0 } else { 1 }
}
impl PieceLists {
    fn empty() -> Self {
        Self {
            squares: [[0; 16]; 2],
            counts: [0; 2],
            slots: [255; 64],
        }
    }
    fn standard() -> Self {
        let mut s = Self::empty();
        s.squares = [
            [4, 0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            [
                60, 56, 57, 58, 59, 61, 62, 63, 48, 49, 50, 51, 52, 53, 54, 55,
            ],
        ];
        s.counts = [16; 2];
        for row in s.squares {
            for (i, sq) in row.into_iter().enumerate() {
                s.slots[sq as usize] = i as u8;
            }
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
                        s.slots[old as usize] = n as u8;
                    }
                    0
                } else {
                    n
                };
                s.squares[c][slot] = sq.0;
                s.slots[sq.index()] = slot as u8;
                s.counts[c] += 1;
            }
        }
        Ok(s)
    }
    fn get(&self, c: usize, i: usize) -> Result<Square> {
        if i >= self.counts[c] as usize {
            return Err(Error::InvalidMove);
        }
        Ok(Square(self.squares[c][i]))
    }
    fn slot(&self, c: usize, sq: Square) -> Result<usize> {
        let i = self.slots[sq.index()] as usize;
        if i >= self.counts[c] as usize || self.squares[c][i] != sq.0 {
            return Err(Error::InvalidMove);
        }
        Ok(i)
    }
    fn remove(&mut self, c: usize, sq: Square) -> Result<()> {
        let i = self.slot(c, sq)?;
        let last = self.counts[c] as usize - 1;
        let tail = self.squares[c][last];
        self.squares[c][i] = tail;
        self.slots[tail as usize] = i as u8;
        self.counts[c] -= 1;
        self.slots[sq.index()] = 255;
        Ok(())
    }
    fn relocate(&mut self, c: usize, from: Square, to: Square) -> Result<()> {
        let i = self.slot(c, from)?;
        self.squares[c][i] = to.0;
        self.slots[from.index()] = 255;
        self.slots[to.index()] = i as u8;
        Ok(())
    }
    fn apply(&mut self, event: MoveEvent) -> Result<()> {
        let c = color_index(event.side);
        if let MoveAction::Piece {
            from,
            to,
            captured,
            castle_rook,
            ..
        } = event.action
        {
            if let Some(v) = captured {
                self.remove(1 - c, v.square)?;
            }
            // Standard SCID3/4 only: rook and king origins/destinations disjoint.
            if let Some(r) = castle_rook {
                self.relocate(c, r.from, r.to)?;
            }
            self.relocate(c, from, to)?;
        }
        Ok(())
    }
}

fn square(n: i32) -> Result<Square> {
    if (0..64).contains(&n) {
        Ok(Square(n as u8))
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
fn decode_move(b: &Board, lists: &PieceLists, byte: u8, cursor: &mut Cursor<'_>) -> Result<Move> {
    let from = lists.get(color_index(b.turn()), (byte >> 4) as usize)?;
    let p = b
        .piece_at(from)
        .filter(|p| p.color == b.turn())
        .ok_or(Error::InvalidMove)?;
    let code = byte & 15;
    let f = i32::from(from.0);
    let (to, promotion) = match p.role {
        Role::Pawn => {
            const DIFF: [i32; 16] = [7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 16];
            let d = DIFF[code as usize] * if b.turn() == Color::White { 1 } else { -1 };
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
                square(i32::from(cursor.byte()?) - 64)?
            } else {
                rook_target(from, code)
            };
            (to, None)
        }
        Role::King => match code {
            0 => return Ok(Move::NULL),
            1..=8 => {
                const DIFF: [i32; 9] = [0, -9, -8, -7, -1, 1, 7, 8, 9];
                (square(f + DIFF[code as usize])?, None)
            }
            9 | 10 => {
                let right = gigachess::types::castle_right_bit(b.turn(), code == 10);
                if b.castling_rights() & (1 << right) == 0 {
                    return Err(Error::InvalidMove);
                }
                return Ok(Move::quiet(from, b.castling_rook_square(right)));
            }
            _ => return Err(Error::InvalidMove),
        },
    };
    if from == to || b.piece_at(to).is_some_and(|p| p.color == b.turn()) {
        return Err(Error::InvalidMove);
    }
    Ok(Move::new(from, to, promotion))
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
        facts: MoveEvent,
    },
    Nag(u8),
    CommentMark,
    VariationStart,
    VariationEnd,
    CommentBytes(&'a [u8]),
}
// Raw streaming physical events. Comment association and portable exchange
// remain separate tasks. A successful scan validates the complete move stream,
// not the complete logical record. Scratch is reused across games.
pub(crate) fn scan<'a>(
    bytes: &'a [u8],
    scratch: &mut Scratch,
    mut visit: impl for<'b> FnMut(Event<'a, 'b>),
) -> Result<()> {
    scratch.stack.clear();
    let mut c = Cursor { bytes, pos: 0 };
    let mut tag_fen = None;
    loop {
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
        if name.is_some_and(|n| n.eq_ignore_ascii_case(b"Variant"))
            && !value.eq_ignore_ascii_case(b"Standard")
            && !value.eq_ignore_ascii_case(b"Chess")
            && !value.is_empty()
        {
            return Err(Error::UnsupportedVariant);
        }
        if name.is_some_and(|n| n.eq_ignore_ascii_case(b"FEN")) {
            tag_fen = Some(value);
        }
        visit(Event::Tag { code, name, value });
    }
    let flags = c.byte()?;
    let fen = if flags & 1 != 0 {
        Some(c.cstring()?)
    } else {
        tag_fen
    };
    let board = if let Some(fen) = fen {
        gigachess::fen::parse_fen(std::str::from_utf8(fen).map_err(|_| Error::InvalidStart)?)
            .map_err(|_| Error::InvalidStart)?
    } else {
        Board::startpos()
    };
    if board.is_chess960() {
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
    let mut parent = None;
    visit(Event::Start {
        flags,
        board: &current.board,
    });
    loop {
        let byte = c.byte().map_err(|_| Error::MissingEnd)?;
        match byte {
            11 => visit(Event::Nag(c.byte()?)),
            12 => visit(Event::CommentMark),
            13 => {
                let p = parent.ok_or(Error::InvalidVariation)?;
                if scratch.stack.len() >= 1024 {
                    return Err(Error::ResourceLimit);
                }
                scratch
                    .stack
                    .try_reserve(1)
                    .map_err(|_| Error::ResourceLimit)?;
                scratch.stack.push(Frame { current, parent });
                current = p;
                // No alternative of a nonexistent first move in this line.
                parent = None;
                visit(Event::VariationStart);
            }
            14 => {
                let frame = scratch.stack.pop().ok_or(Error::InvalidVariation)?;
                current = frame.current;
                parent = frame.parent;
                visit(Event::VariationEnd);
            }
            15 => {
                if !scratch.stack.is_empty() {
                    return Err(Error::InvalidVariation);
                }
                visit(Event::CommentBytes(c.take(c.remaining())?));
                return Ok(());
            }
            _ => {
                let word = decode_move(&current.board, &current.lists, byte, &mut c)?;
                let event =
                    MoveEvent::from_validated(&current.board, word).ok_or(Error::InvalidMove)?;
                let before = current;
                current.board.play(word).map_err(|_| Error::InvalidMove)?;
                current.lists.apply(event)?;
                current.ply = current.ply.checked_add(1).ok_or(Error::ResourceLimit)?;
                parent = Some(before);
                visit(Event::Move {
                    word,
                    ply: current.ply,
                    depth: scratch.stack.len(),
                    board: &current.board,
                    facts: event,
                });
            }
        }
    }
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
            Event::CommentBytes(b"a\0") => seen |= 16,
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
                        Event::VariationStart => branches += 1,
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
