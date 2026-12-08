//! Paired full vs certified prefix opening traversal, same bodies and exact rows.
#[allow(dead_code)]
#[path = "../src/annotations.rs"]
mod annotations;
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/driver.rs"]
mod driver;
#[allow(dead_code)]
#[path = "../src/logical_reader.rs"]
mod logical_reader;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/native_pages.rs"]
mod native_pages;
#[allow(dead_code)]
#[path = "../src/opening.rs"]
mod opening;
#[allow(dead_code)]
#[path = "../src/postings.rs"]
mod postings;
#[allow(dead_code)]
#[path = "../src/ranking.rs"]
mod ranking;
#[allow(dead_code)]
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    GameId,
    query::{Cancellation, ExactPosition},
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let raw = std::fs::read(&p)?;
    let index = codec::Index::parse(&raw)?;
    let games = std::fs::read(p.with_extension("sg4"))?;
    let mut bits = codec::reachability::Certified::new(index.len(), usize::MAX)?;
    let mut scratch = codec::Scratch::default();
    for id in 0..index.len() {
        bits.verify(
            id,
            index.view(id).ok_or("header")?,
            index.record(id, &games)?,
            &mut scratch,
            None,
        )?;
    }
    print!(
        "{{\"records\":{},\"certified\":{},\"workloads\":[",
        index.len(),
        bits.count()
    );
    let targets = [
        ("initial", gigachess::Board::startpos()),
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
    ];
    for (i, (label, b)) in targets.into_iter().enumerate() {
        let target = ExactPosition::from_board(&b);
        let probe = codec::reachability::Probe::new(&target);
        let mut expected = vec![];
        let mut matches = 0;
        for id in 0..index.len() {
            let h = index.view(id).ok_or("header")?;
            let body = index.record(id, &games)?;
            let row = if h.flags() & 8 != 0 {
                None
            } else {
                opening::first(
                    GameId(id as u64),
                    body,
                    &target,
                    &mut scratch,
                    Cancellation::default(),
                )?
            };
            if bits.excludes(id, h, probe) {
                assert!(row.is_none());
            }
            if bits.contains(id) {
                assert_eq!(
                    search::native_exact(h, body, &target, &mut scratch)?,
                    search::native_exact_certified(
                        body,
                        &target,
                        &mut scratch,
                        Cancellation::default()
                    )?
                );

                assert_eq!(
                    row,
                    opening::first_certified(
                        GameId(id as u64),
                        body,
                        &target,
                        &mut scratch,
                        Cancellation::default()
                    )?
                );
            }
            matches += usize::from(row.is_some());
            expected.push(row);
        }
        if i > 0 {
            print!(",");
        }
        print!("{{\"target\":\"{label}\",\"matches\":{matches},\"samples\":[");
        for pair in 0..21 {
            for j in 0..2 {
                let prefix = (pair + j) % 2 == 0;
                let t = Instant::now();
                for (id, want) in expected.iter().enumerate() {
                    let h = index.view(id).ok_or("header")?;
                    let row = if h.flags() & 8 != 0 || bits.excludes(id, h, probe) {
                        None
                    } else {
                        let body = index.record(id, &games)?;
                        if prefix && bits.contains(id) {
                            opening::first_certified(
                                GameId(id as u64),
                                body,
                                &target,
                                &mut scratch,
                                Cancellation::default(),
                            )?
                        } else {
                            opening::first(
                                GameId(id as u64),
                                body,
                                &target,
                                &mut scratch,
                                Cancellation::default(),
                            )?
                        }
                    };
                    assert_eq!(&row, want);
                    black_box(row);
                }
                let ns = t.elapsed().as_nanos();
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!(
                    "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                    if prefix { "prefix" } else { "full" }
                );
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
