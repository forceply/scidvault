//! Development-only diagnostic; not an advertised library capability.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
use codec::{Event, Index, Names, Scratch};
use gigachess::move_event::MoveAction;
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("missing index")?);
    let verify = std::env::args().nth(2).as_deref() == Some("verify");
    let start = Instant::now();
    let index_bytes = std::fs::read(&path)?;
    let index = Index::parse(&index_bytes)?;
    let names = Names::parse(&std::fs::read(path.with_extension("sn4"))?)?;
    let games = std::fs::read(path.with_extension("sg4"))?;
    let opened = start.elapsed().as_nanos();
    let start = Instant::now();
    let mut scratch = Scratch::default();
    let mut mainline = 0u64;
    let mut all = 0u64;
    for id in 0..index.len() {
        let entry = index.entry(id).ok_or("missing index entry")?;
        for (kind, name) in [
            (0, entry.white),
            (0, entry.black),
            (1, entry.event),
            (2, entry.site),
            (3, entry.round),
        ] {
            black_box(names.get(kind, name).ok_or("missing name")?);
        }
        codec::scan(index.record(id, &games)?, &mut scratch, |event| {
            if let Event::Move {
                word, depth, facts, ..
            } = event
            {
                all += 1;
                if depth == 0 {
                    mainline += 1;
                    if verify {
                        let normalized = match facts.action {
                            MoveAction::Piece {
                                from,
                                to,
                                castle_rook: Some(_),
                                ..
                            } => gigachess::Move::quiet(from, to),
                            _ => word,
                        };
                        print!("{normalized} ");
                    }
                }
            }
            black_box(event);
        })?;
        if verify {
            println!();
        }
    }
    let elapsed = start.elapsed().as_nanos();
    if !verify {
        println!(
            "{{\"games\":{},\"mainline\":{},\"all_moves\":{},\"open_ns\":{},\"scan_ns\":{}}}",
            index.len(),
            mainline,
            all,
            opened,
            elapsed
        );
    }
    Ok(())
}
