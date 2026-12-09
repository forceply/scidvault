//! One-bit certification of native home-pawn summaries. No trust in raw
//! index data before complete physical validation against the actual body.
use super::{Event, IndexRecord, Scratch, scan_variant_cancelable, si5};
use chessdb::query::ExactPosition;
use gigachess::{Board, Color, Role};

pub(crate) trait SummaryRow: Copy {
    fn flags(self) -> u32;
    fn home_pawn_data(self) -> [u8; 9];
}
impl SummaryRow for IndexRecord<'_> {
    fn flags(self) -> u32 {
        self.flags()
    }
    fn home_pawn_data(self) -> [u8; 9] {
        self.home_pawn_data()
    }
}
impl SummaryRow for si5::RowView<'_> {
    fn flags(self) -> u32 {
        self.flags()
    }
    fn home_pawn_data(self) -> [u8; 9] {
        self.home_pawn_data()
    }
}
fn mask(board: &Board) -> u16 {
    let white = (board.piece_bb(Color::White, Role::Pawn) >> 8) as u8;
    let black = (board.piece_bb(Color::Black, Role::Pawn) >> 48) as u8;
    u16::from(white.reverse_bits()) << 8 | u16::from(black.reverse_bits())
}
#[derive(Clone, Copy)]
pub(crate) struct Probe {
    mask: u16,
    initial: bool,
}
impl Probe {
    pub fn new(target: &ExactPosition) -> Self {
        let key = target.key();
        let white = (u64::from_le_bytes(key[..8].try_into().unwrap()) >> 8) as u8;
        let black = (u64::from_le_bytes(key[48..56].try_into().unwrap()) >> 48) as u8;
        Self {
            mask: u16::from(white.reverse_bits()) << 8 | u16::from(black.reverse_bits()),
            initial: *target == ExactPosition::from_board(&Board::startpos()),
        }
    }
    pub fn permits(self, raw: [u8; 9]) -> bool {
        if raw[0] > 16 {
            return true;
        }
        let mut current = 0xffffu16;
        if current == self.mask {
            return true;
        }
        for i in 0..usize::from(raw[0]) {
            let bit = (raw[1 + i / 2] >> if i.is_multiple_of(2) { 4 } else { 0 }) & 15;
            current &= !(1u16 << bit);
            if current == self.mask {
                return true;
            }
            if current & self.mask != self.mask {
                return false;
            }
        }
        false
    }
}
pub(crate) struct Certified {
    bits: Vec<u64>,
    count: usize,
}
impl Certified {
    pub fn new(records: usize, max_bytes: usize) -> super::Result<Self> {
        let words = records.div_ceil(64);
        let bytes = words.checked_mul(8).ok_or(super::Error::ResourceLimit)?;
        if bytes > max_bytes {
            return Err(super::Error::ResourceLimit);
        }
        let mut bits = Vec::new();
        bits.try_reserve_exact(words)
            .map_err(|_| super::Error::ResourceLimit)?;
        if bits.capacity().saturating_mul(8) > max_bytes {
            return Err(super::Error::ResourceLimit);
        }
        bits.resize(words, 0);
        Ok(Self { bits, count: 0 })
    }
    pub fn bytes(&self) -> usize {
        self.bits.capacity() * 8
    }
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn contains(&self, id: usize) -> bool {
        self.bits
            .get(id / 64)
            .is_some_and(|w| w & (1u64 << (id % 64)) != 0)
    }
    // Only a complete successful physical scan may set a bit.
    pub fn verify(
        &mut self,
        id: usize,
        header: IndexRecord<'_>,
        body: &[u8],
        scratch: &mut Scratch,
        stop: Option<&dyn Fn() -> bool>,
    ) -> super::Result<()> {
        self.verify_variant::<false>(id, header, body, false, scratch, stop)
    }
    pub fn verify_variant<const SI5: bool>(
        &mut self,
        id: usize,
        header: impl SummaryRow,
        body: &[u8],
        chess960: bool,
        scratch: &mut Scratch,
        stop: Option<&dyn Fn() -> bool>,
    ) -> super::Result<()> {
        if verify_signature_variant::<SI5>(header, body, chess960, scratch, stop)? {
            let bit = 1u64 << (id % 64);
            let word = self
                .bits
                .get_mut(id / 64)
                .ok_or(super::Error::InvalidIndex)?;
            if *word & bit == 0 {
                *word |= bit;
                self.count += 1;
            }
        }
        Ok(())
    }
    /// Separate certificate for a verified standard-start, promotion-free
    /// mainline with an exact terminal material summary. All role counts
    /// can only decrease along such a mainline. No custom-start assumption.
    pub fn verify_material5(
        &mut self,
        id: usize,
        header: si5::RowView<'_>,
        body: &[u8],
        scratch: &mut Scratch,
        stop: Option<&dyn Fn() -> bool>,
    ) -> super::Result<()> {
        if header.flags() & 8 != 0 {
            return Ok(());
        }
        let mut valid = false;
        let mut terminal = None;
        scan_variant_cancelable::<true>(
            body,
            scratch,
            header.chess960(),
            stop,
            |event| match event {
                Event::Start { board, .. } => {
                    valid = !board.is_chess960() && *board == Board::startpos()
                }
                Event::Move {
                    facts, depth: 0, ..
                } if valid => {
                    if let gigachess::move_event::MoveAction::Piece {
                        mover,
                        resulting_role,
                        ..
                    } = facts.action
                        && mover.role != resulting_role
                    {
                        valid = false;
                    }
                }
                Event::CommentBytes { board, .. } if valid => {
                    terminal = Some(super::logical_writer::material(board))
                }
                _ => {}
            },
        )?;
        if valid && terminal == Some(header.material()) {
            let word = self
                .bits
                .get_mut(id / 64)
                .ok_or(super::Error::InvalidIndex)?;
            let bit = 1u64 << (id % 64);
            if *word & bit == 0 {
                *word |= bit;
                self.count += 1;
            }
        }
        Ok(())
    }
    /// Split the existing final allocation into disjoint word-aligned
    /// ranges. No copied bitmaps or shared mutable words.
    pub fn words_mut(&mut self) -> &mut [u64] {
        &mut self.bits
    }
    pub fn recount(&mut self) {
        self.count = self.bits.iter().map(|w| w.count_ones() as usize).sum();
    }
    // Only exact unbounded mainline membership may use the positive proof.
    pub fn membership(&self, id: usize, h: impl SummaryRow, probe: Probe) -> Option<bool> {
        if !self.contains(id) {
            return None;
        }
        if probe.initial {
            return Some(true);
        }
        if !probe.permits(h.home_pawn_data()) {
            return Some(false);
        }
        None
    }
    pub fn excludes(&self, id: usize, h: impl SummaryRow, probe: Probe) -> bool {
        self.contains(id) && !probe.permits(h.home_pawn_data())
    }
}
/// Conservative count envelope only, with unknown geometry represented by
/// all possible squares and no always-occupied square. Only callers holding
/// the separate material certificate may use this native terminal field.
pub(crate) fn material_bounds(raw: u32) -> chessdb_exec::material::MaterialBounds {
    let mut min = [0i16; 12];
    for (i, shift) in [12, 0].into_iter().enumerate() {
        let side = raw >> shift;
        min[i * 6..i * 6 + 6].copy_from_slice(&[
            (side & 15) as i16,
            ((side >> 4) & 3) as i16,
            ((side >> 6) & 3) as i16,
            ((side >> 8) & 3) as i16,
            ((side >> 10) & 3) as i16,
            1,
        ]);
    }
    chessdb_exec::material::MaterialBounds {
        min,
        max: [8, 2, 2, 2, 1, 1, 8, 2, 2, 2, 1, 1],
        ever: [u64::MAX; 12],
        always: [0; 12],
    }
}
pub(crate) fn verify_signature(
    header: IndexRecord<'_>,
    body: &[u8],
    scratch: &mut Scratch,
    stop: Option<&dyn Fn() -> bool>,
) -> super::Result<bool> {
    verify_signature_variant::<false>(header, body, false, scratch, stop)
}
fn verify_signature_variant<const SI5: bool>(
    header: impl SummaryRow,
    body: &[u8],
    chess960: bool,
    scratch: &mut Scratch,
    stop: Option<&dyn Fn() -> bool>,
) -> super::Result<bool> {
    if header.flags() & 8 != 0 {
        return Ok(false);
    }
    let mut valid = false;
    let mut previous = 0xffffu16;
    let mut summary = [0u8; 9];
    scan_variant_cancelable::<SI5>(body, scratch, chess960, stop, |event| match event {
        Event::Start { board, .. } => valid = !board.is_chess960() && *board == Board::startpos(),
        Event::Move {
            board, depth: 0, ..
        } if valid => {
            let next = mask(board);
            let removed = previous & !next;
            if next & !previous != 0 || removed.count_ones() > 1 {
                valid = false;
                return;
            }
            if removed != 0 {
                let n = usize::from(summary[0]);
                if n >= 16 {
                    valid = false;
                    return;
                }
                summary[1 + n / 2] |=
                    (removed.trailing_zeros() as u8) << if n.is_multiple_of(2) { 4 } else { 0 };
                summary[0] += 1;
                previous = next;
            }
        }
        _ => {}
    })?;
    let raw = header.home_pawn_data();
    Ok(valid
        && summary[0] == raw[0]
        && (0..usize::from(raw[0])).all(|i| {
            let shift = if i.is_multiple_of(2) { 4 } else { 0 };
            (summary[1 + i / 2] >> shift) & 15 == (raw[1 + i / 2] >> shift) & 15
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::Index;
    #[test]
    fn material_certificate_requires_verified_terminal_and_standard_start() {
        let mut cert = Certified::new(3, 8).unwrap();
        let mut scratch = Scratch::default();
        let body = [0, 0, 0xcf, 15];
        let mut row = si5::Row {
            length: 4,
            ..Default::default()
        };
        let bytes = row.encode().unwrap();
        cert.verify_material5(
            0,
            si5::Index::parse(&bytes).unwrap().view(0).unwrap(),
            &body,
            &mut scratch,
            None,
        )
        .unwrap();
        assert!(!cert.contains(0));
        row.material = super::super::logical_writer::material(&Board::startpos());
        let bytes = row.encode().unwrap();
        let h = si5::Index::parse(&bytes).unwrap().view(0).unwrap();
        cert.verify_material5(1, h, &body, &mut scratch, None)
            .unwrap();
        assert!(cert.contains(1));
        assert!(
            cert.verify_material5(2, h, &body[..3], &mut scratch, None)
                .is_err()
        );
        assert!(!cert.contains(2));
        let bounds = material_bounds(row.material);
        assert_eq!(bounds.min, bounds.max);
        let mut q = chessdb::material::MaterialCondition::default();
        q.white.queens = Some(chessdb::material::Count::exactly(0));
        let m = chessdb_exec::material::Material::new(&q).unwrap();
        assert!(!m.may_match_bounds(&bounds));
        assert!(
            chessdb_exec::material::Material::new(&Default::default())
                .unwrap()
                .may_match_bounds(&bounds)
        );
    }

    #[test]
    fn si5_summary_certification_admits_only_verified_standard_rows() {
        let mut bits = Certified::new(3, 8).unwrap();
        let mut scratch = Scratch::default();
        let mut row = si5::Row {
            length: 4,
            ..Default::default()
        };
        let mut encoded = row.encode().unwrap();
        let start = Probe::new(&ExactPosition::from_board(&Board::startpos()));
        let body = [0, 0, 0xcf, 15];
        let index = si5::Index::parse(&encoded).unwrap();
        bits.verify_variant::<true>(0, index.view(0).unwrap(), &body, false, &mut scratch, None)
            .unwrap();
        assert!(!bits.contains(0));
        let mut board = Board::startpos();
        board
            .play(gigachess::Move::quiet(
                gigachess::Square(12),
                gigachess::Square(28),
            ))
            .unwrap();
        let removed = !mask(&board);
        assert_eq!(removed.count_ones(), 1);
        row.home_count = 1;
        row.home[0] = (removed.trailing_zeros() as u8) << 4;
        encoded = row.encode().unwrap();
        let index = si5::Index::parse(&encoded).unwrap();
        let header = index.view(0).unwrap();
        bits.verify_variant::<true>(1, header, &body, false, &mut scratch, None)
            .unwrap();
        assert!(bits.contains(1));
        assert_eq!(bits.membership(1, header, start), Some(true));
        assert!(
            bits.verify_variant::<true>(2, header, &body[..3], false, &mut scratch, None)
                .is_err()
        );
        assert!(!bits.contains(2));
    }
    #[test]
    fn certification_rejects_wrong_summary_and_bad_body() {
        let mut raw = vec![0u8; 229];
        raw[..8].copy_from_slice(b"Scid.si\0");
        raw[8..10].copy_from_slice(&400u16.to_be_bytes());
        raw[16] = 1;
        let mut scratch = Scratch::default();
        let mut bits = Certified::new(1, 8).unwrap();
        let start = Probe::new(&ExactPosition::from_board(&Board::startpos()));
        let h = Index::parse(&raw).unwrap().view(0).unwrap();
        assert!(
            bits.verify(0, h, &[0, 0, 0xcf, 15], &mut scratch, None)
                .is_ok()
        );
        assert!(!bits.contains(0)); // incorrect zero-departure summary
        assert!(
            bits.verify(0, h, &[0, 0, 0xcf], &mut scratch, None)
                .is_err()
        );
        assert!(!bits.contains(0));
        assert_eq!(
            bits.verify(0, h, &[0, 0, 15], &mut scratch, Some(&|| true)),
            Err(super::super::Error::Cancelled)
        );
        assert!(!bits.contains(0));
        bits.verify(0, h, &[0, 0, 15], &mut scratch, None).unwrap();
        assert_eq!(bits.membership(0, h, start), Some(true));
        assert!(Certified::new(65, 8).is_err());
    }
}
