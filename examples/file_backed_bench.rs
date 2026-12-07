//! Development-only diagnostic; not an advertised library capability.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
use codec::Event;
use gigachess::move_event::MoveAction;
use source::{Limits, Scratch, Source};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("missing index")?);
    let verify = std::env::args().any(|a| a == "verify");
    let window = std::env::args().any(|a| a == "window");
    let start = Instant::now();
    let source = Source::open(
        &path,
        Limits {
            index_bytes: 1 << 30,
            name_bytes: 1 << 30,
        },
    )?;
    let opened = start.elapsed().as_nanos();
    let start = Instant::now();
    let mut scratch = Scratch::default();
    let mut mainline = 0u64;
    let mut all = 0u64;
    let games = source.read(|session| {
        let mut sequential = if window {
            Some(session.sequential(1 << 20)?)
        } else {
            None
        };
        for id in 0..session.len() {
            let entry = session.header(id).ok_or(codec::Error::InvalidIndex)?;
            for (kind, name) in [0, 0, 1, 2, 3].into_iter().zip(entry.name_ids()) {
                black_box(
                    session
                        .names()
                        .get(kind, name)
                        .ok_or(codec::Error::InvalidIndex)?,
                );
            }
            let visit = |event: Event<'_, '_>| {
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
            };
            if let Some(reader) = &mut sequential {
                reader.scan(id, visit)?;
            } else {
                session.scan(id, &mut scratch, visit)?;
            }
            if verify {
                println!();
            }
        }
        Ok(session.len())
    })?;
    let elapsed = start.elapsed().as_nanos();
    if !verify {
        println!(
            "{{\"games\":{},\"mainline\":{},\"all_moves\":{},\"open_ns\":{},\"scan_ns\":{}}}",
            games, mainline, all, opened, elapsed
        );
    }
    Ok(())
}
