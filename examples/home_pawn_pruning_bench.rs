//! Research-only verified reachability summary. Never trust on-disk
//! summary bytes for exclusion without replay/validation.
#[allow(dead_code)]
#[path = "../src/annotations.rs"]
mod annotations;
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::query::ExactPosition;
use gigachess::{Board, Color, Role};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn mask(b: &Board) -> u16 {
    let white = (b.piece_bb(Color::White, Role::Pawn) >> 8) as u8;
    let black = (b.piece_bb(Color::Black, Role::Pawn) >> 48) as u8;
    u16::from(white.reverse_bits()) << 8 | u16::from(black.reverse_bits())
}
/// 0..16 count, 255 unknown: never exclude unsupported/custom games.
/// Each nibble records a home-square pawn departure from the mainline.
#[derive(Clone, Copy)]
struct Summary([u8; 9]);
impl Summary {
    fn unknown() -> Self {
        Self([255; 9])
    }
    fn derive(body: &[u8], scratch: &mut codec::Scratch) -> Result<Self, codec::Error> {
        let mut s = Self::unknown();
        let mut previous = 0xffffu16;
        codec::scan(body, scratch, |event| match event {
            codec::Event::Start { board, .. } => {
                if *board == Board::startpos() {
                    s = Self([0; 9]);
                }
            }
            codec::Event::Move {
                board, depth: 0, ..
            } if s.0[0] != 255 => {
                let next = mask(board);
                let removed = previous & !next;
                if next & !previous != 0 || removed.count_ones() > 1 {
                    s = Self::unknown();
                    return;
                }
                if removed != 0 {
                    let n = s.0[0] as usize;
                    if n >= 16 {
                        s = Self::unknown();
                        return;
                    }
                    let square = removed.trailing_zeros() as u8;
                    s.0[1 + n / 2] |= square << if n.is_multiple_of(2) { 4 } else { 0 };
                    s.0[0] += 1;
                    previous = next;
                }
            }
            _ => {}
        })?;
        Ok(s)
    }
    fn permits(self, target: u16) -> bool {
        if self.0[0] > 16 {
            return true;
        }
        let mut current = 0xffffu16;
        if current == target {
            return true;
        }
        for i in 0..self.0[0] as usize {
            let bit = (self.0[1 + i / 2] >> if i.is_multiple_of(2) { 4 } else { 0 }) & 15;
            current &= !(1u16 << bit);
            if current == target {
                return true;
            }
            if current & target != target {
                return false;
            }
        }
        false
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let raw = std::fs::read(&p)?;
    let index = codec::Index::parse(&raw)?;
    let games = std::fs::read(p.with_extension("sg4"))?;
    let mut summaries = Vec::with_capacity(index.len());
    let mut verified = vec![0u64; index.len().div_ceil(64)];
    let mut scratch = codec::Scratch::default();
    let mut known = 0;
    let mut native_agreement = 0;
    let start = Instant::now();
    for id in 0..index.len() {
        let h = index.view(id).ok_or("header")?;
        // A deleted row is excluded by lifecycle semantics, not summary.
        let s = if h.flags() & 8 != 0 {
            Summary::unknown()
        } else {
            Summary::derive(index.record(id, &games)?, &mut scratch)?
        };
        if s.0[0] != 255 {
            known += 1;
            let raw = h.home_pawn_data();
            assert_eq!(raw, h.decode().home_pawn_data);
            // Compare meaningful nibbles only, not unused padding.
            if s.0[0] == raw[0]
                && (0..usize::from(raw[0])).all(|i| {
                    (s.0[1 + i / 2] >> if i.is_multiple_of(2) { 4 } else { 0 }) & 15
                        == (raw[1 + i / 2] >> if i.is_multiple_of(2) { 4 } else { 0 }) & 15
                })
            {
                native_agreement += 1;
                verified[id / 64] |= 1u64 << (id % 64);
            }
        }
        summaries.push(s);
    }
    let build = start.elapsed().as_nanos();
    // Representative early opening targets; exact identity remains shared.
    let targets = [
        ("initial", Board::startpos()),
        (
            "e4",
            gigachess::fen::parse_fen(
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
            )?,
        ),
        (
            "d4",
            gigachess::fen::parse_fen(
                "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
            )?,
        ),
        (
            "c4",
            gigachess::fen::parse_fen(
                "rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR b KQkq - 0 1",
            )?,
        ),
        (
            "e4-e5",
            gigachess::fen::parse_fen(
                "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2",
            )?,
        ),
    ];
    print!(
        "{{\"records\":{},\"known\":{known},\"native_summary_agreement\":{native_agreement},\"build_ns\":{build},\"retained_bytes\":{},\"bitmap_bytes\":{},\"workloads\":[",
        index.len(),
        summaries.capacity() * std::mem::size_of::<Summary>(),
        verified.capacity() * 8
    );
    for (i, (label, b)) in targets.into_iter().enumerate() {
        let target = ExactPosition::from_board(&b);
        let target_mask = mask(&b);
        let mut matches = 0;
        let mut excluded = 0;
        let mut expected = Vec::with_capacity(index.len());
        for (id, &s) in summaries.iter().enumerate() {
            let h = index.view(id).ok_or("header")?;
            let yes = search::native_exact(h, index.record(id, &games)?, &target, &mut scratch)?;
            if !s.permits(target_mask) {
                assert!(!yes, "false negative {id} {label}");
                excluded += 1;
            }
            matches += usize::from(yes);
            expected.push(yes);
        }
        if i > 0 {
            print!(",");
        }
        print!(
            "{{\"workload\":\"{label}\",\"matches\":{matches},\"excluded\":{excluded},\"samples\":["
        );
        for pair in 0..21 {
            for j in 0..4 {
                let mode = (pair + j) % 4;
                let t = Instant::now();
                let mut checksum = 0u64;
                for (id, &s) in summaries.iter().enumerate() {
                    let h = index.view(id).ok_or("header")?;
                    let certified = (verified[id / 64] >> (id % 64)) & 1 != 0;
                    let got = match mode {
                        0 => search::native_exact(
                            h,
                            index.record(id, &games)?,
                            &target,
                            &mut scratch,
                        )?,
                        1 if !s.permits(target_mask) => false,
                        2 | 3 if certified && !Summary(h.home_pawn_data()).permits(target_mask) => {
                            false
                        }
                        // Exact start position and a verified standard initial
                        // board establish existence without another replay.
                        3 if certified && label == "initial" => true,
                        _ => search::native_exact(
                            h,
                            index.record(id, &games)?,
                            &target,
                            &mut scratch,
                        )?,
                    };
                    assert_eq!(got, expected[id]);
                    if got {
                        checksum = checksum.wrapping_add(id as u64 + 1);
                    }
                }
                let ns = t.elapsed().as_nanos();
                black_box(checksum);
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!(
                    "{{\"pair\":{pair},\"mode\":\"{}\",\"ns\":{ns}}}",
                    [
                        "unpruned",
                        "verified-pruning",
                        "verified-bitmap",
                        "bitmap-with-initial"
                    ][mode]
                );
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_and_unknown_are_conservative() {
        let s = Summary([2, 0x31, 0, 0, 0, 0, 0, 0, 0]);
        assert!(s.permits(0xffff));
        assert!(s.permits(0xfff7));
        assert!(s.permits(0xfff5));
        assert!(!s.permits(0xfffd));
        assert!(!s.permits(0xfff4));
        assert!(Summary::unknown().permits(0));
    }
}
