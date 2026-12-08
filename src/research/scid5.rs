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
        let p = id.checked_mul(56)?;
        Some(Row::decode(
            self.0.get(p..p.checked_add(56)?)?.try_into().ok()?,
        ))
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
        let end = self
            .offset
            .checked_add(u64::from(self.length))
            .ok_or(Error::Range)?;
        if self.length == 0 || end > size || self.offset / 131072 != (end - 1) / 131072 {
            return Err(Error::Range);
        }
        Ok(self.offset..end)
    }
}
/// Borrow the original payload; no per-name text copying, no guessing encoding.
/// Retain unknown database-info items and their ordering.
pub(crate) struct Names<'a> {
    bytes: &'a [u8],
    names: [Vec<Range<usize>>; 4],
    info: Vec<Range<usize>>,
}
fn varint(bytes: &[u8], pos: &mut usize) -> Result<u64> {
    let mut n = 0u64;
    for i in 0..10 {
        let b = *bytes.get(*pos).ok_or(Error::Name)?;
        *pos += 1;
        if i == 9 && b > 1 {
            return Err(Error::Name);
        }
        n |= u64::from(b & 127) << (i * 7);
        if b & 128 == 0 {
            return Ok(n);
        }
    }
    Err(Error::Name)
}
impl<'a> Names<'a> {
    pub fn parse(bytes: &'a [u8], max_spans: usize) -> Result<Self> {
        let mut n = Self {
            bytes,
            names: Default::default(),
            info: vec![],
        };
        let mut pos = 0;
        let mut count = 0usize;
        while pos < bytes.len() {
            let word = varint(bytes, &mut pos)?;
            let len = usize::try_from(word >> 3).map_err(|_| Error::Limit)?;
            let end = pos.checked_add(len).ok_or(Error::Name)?;
            let payload = bytes.get(pos..end).ok_or(Error::Name)?;
            if payload.contains(&0) {
                return Err(Error::Name);
            }
            let spans = match word & 7 {
                k @ 0..=3 => &mut n.names[k as usize],
                4 => &mut n.info,
                _ => return Err(Error::Name),
            };
            count = count.checked_add(1).ok_or(Error::Limit)?;
            if count > max_spans {
                return Err(Error::Limit);
            }
            spans.try_reserve(1).map_err(|_| Error::Limit)?;
            spans.push(pos..end);
            pos = end;
        }
        Ok(n)
    }
    pub fn get(&self, kind: usize, id: u32) -> Option<&'a [u8]> {
        self.bytes
            .get(self.names.get(kind)?.get(id as usize)?.clone())
    }
    pub fn info(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        self.info.iter().map(|r| &self.bytes[r.clone()])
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
            assert_eq!(Row::decode(&bytes).encode().unwrap(), bytes);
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
    fn names_longer_than_legacy_and_multibyte_length() {
        let mut b = vec![0x80, 0x20]; // 512 bytes, type 0
        b.extend(vec![b'a'; 512]);
        let n = Names::parse(&b, 1).unwrap();
        assert_eq!(n.get(0, 0).unwrap().len(), 512);
    }
}
