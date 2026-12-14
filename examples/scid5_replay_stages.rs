//! Native-only stage attribution. All checked arms use the same full physical
//! move/variation validation; comment association is deliberately out of scope.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/logical_reader.rs"]
mod logical_reader;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;
use chessdb::query::ExactPosition;
use gigachess::{Board, Move};
use std::{hint::black_box, path::PathBuf, time::Instant};

fn mix(hash: &mut u64, value: u64) {
    *hash = (*hash ^ value).wrapping_mul(1099511628211);
}

fn observe(board: &Board, targets: &[ExactPosition], hits: &mut u8) {
    for (i, target) in targets.iter().enumerate() {
        if *hits & (1 << i) == 0 && target.holds(board) {
            *hits |= 1 << i;
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let mode = args
        .next()
        .ok_or("mode")?
        .into_string()
        .map_err(|_| "mode")?;
    assert!(["read", "checked", "direct", "stage", "staged"].contains(&mode.as_str()));
    let staging = matches!(mode.as_str(), "stage" | "staged");
    let direct = mode == "direct";
    let replay = mode == "staged";
    let targets = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
        "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
    ]
    .map(|fen| ExactPosition::from_board(&gigachess::fen::parse_fen(fen).unwrap()));
    let t = Instant::now();
    let db = source5::Source::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    let open_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let result = db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = codec::Scratch::default();
        let mut words = Vec::<Move>::new();
        let mut bytes = 0u64;
        let mut all_plies = 0u64;
        let mut mainline_plies = 0u64;
        let mut branches = 0u64;
        let mut move_digest = 0xcbf29ce484222325u64;
        let mut membership_digest = 0xcbf29ce484222325u64;
        let mut matches = [0u64; 3];
        let mut staged_capacity = 0usize;
        let mut staged_growths = 0u64;
        for i in 0..s.len() {
            let record = reader.record_input(i)?;
            bytes += record.body().len() as u64;
            if mode == "read" {
                black_box(record.body());
                continue;
            }
            let mut start = None;
            let mut hits = 0u8;
            let mut failure = false;
            words.clear();
            mix(&mut move_digest, i as u64);
            codec::scan_post_boards_variant::<true>(
                record.body(),
                &mut scratch,
                record.row_view().chess960(),
                None,
                |event| match event {
                    codec::Event::Start { board, .. } => {
                        if staging {
                            start = Some(*board);
                        }
                        if direct {
                            observe(board, &targets, &mut hits);
                        }
                    }
                    codec::Event::Move {
                        word, depth, board, ..
                    } => {
                        all_plies += 1;
                        mix(&mut move_digest, u64::from(word.word()));
                        mix(&mut move_digest, depth as u64);
                        if depth == 0 {
                            mainline_plies += 1;
                            if staging && !failure {
                                let before = words.capacity();
                                if words.try_reserve(1).is_err() {
                                    failure = true;
                                } else {
                                    staged_growths += u64::from(words.capacity() != before);
                                    words.push(word);
                                }
                            }
                            if direct {
                                observe(board, &targets, &mut hits);
                            }
                        }
                    }
                    codec::Event::VariationStart { .. } => branches += 1,
                    _ => {}
                },
            )?;
            if failure {
                return Err(source::Error::ResourceLimit);
            }
            if staging {
                staged_capacity =
                    staged_capacity.max(words.capacity() * std::mem::size_of::<Move>());
                black_box(&words);
            }
            if replay {
                let mut board = start.ok_or(codec::Error::InvalidStart)?;
                observe(&board, &targets, &mut hits);
                for &word in &words {
                    board
                        .play_fast(word)
                        .map_err(|_| codec::Error::InvalidMove)?;
                    observe(&board, &targets, &mut hits);
                }
            }
            if direct || replay {
                mix(&mut membership_digest, u64::from(hits));
                for (j, count) in matches.iter_mut().enumerate() {
                    *count += u64::from(hits & (1 << j) != 0);
                }
            }
        }
        Ok((
            s.len(),
            bytes,
            all_plies,
            mainline_plies,
            branches,
            move_digest,
            membership_digest,
            matches,
            staged_capacity,
            staged_growths,
        ))
    })?;
    let scan_ns = t.elapsed().as_nanos();
    let (
        records,
        bytes,
        all_plies,
        mainline_plies,
        branches,
        move_digest,
        membership_digest,
        matches,
        staged_capacity,
        staged_growths,
    ) = result;
    println!(
        r#"{{"mode":"{mode}","records":{records},"bytes":{bytes},"all_plies":{all_plies},"mainline_plies":{mainline_plies},"branches":{branches},"move_digest":"{move_digest:016x}","membership_digest":"{membership_digest:016x}","matches":{matches:?},"staged_capacity":{staged_capacity},"staged_growths":{staged_growths},"open_ns":{open_ns},"scan_ns":{scan_ns}}}"#
    );
    Ok(())
}
