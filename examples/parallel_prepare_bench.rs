//! Parallel preparation of one immutable certification bitmap.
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
    query::{ExactPosition, Expr, Query},
    read::{Database as DatabaseContract, OpeningCount},
    record::Cancel,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let pairs: usize = std::env::args().nth(2).map_or(Ok(21), |s| s.parse())?;
    assert!(pairs > 0);
    let limits = source::Limits {
        index_bytes: 512 << 20,
        name_bytes: 512 << 20,
    };
    let cancel = Cancel::default();
    let start = ExactPosition::from_board(&gigachess::Board::startpos());
    let e4 = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let all = Query::new(Expr::True);
    let reference = driver::Database::open(&path, limits)?;
    let expected = reference.read(&cancel, |s| {
        s.prepare_reachability(64 << 20)?;
        Ok((
            s.reachability_info().unwrap(),
            s.opening_count(&all, &start)?,
            s.opening_count(&all, &e4)?,
        ))
    })?;
    drop(reference);
    print!(
        "{{\"certified\":{},\"bitmap_bytes\":{},\"initial_count\":{},\"e4_count\":{},\"available_parallelism\":{},\"samples\":[",
        expected.0.0,
        expected.0.1,
        expected.1,
        expected.2,
        std::thread::available_parallelism()?.get()
    );
    let workers = [1, 2, 4, 8];
    for pair in 0..pairs {
        for j in 0..workers.len() {
            let w = workers[(pair + j) % workers.len()];
            let db = driver::Database::open(&path, limits)?;
            let t = Instant::now();
            db.read(&cancel, |s| {
                s.prepare_reachability_with_workers(64 << 20, w)
            })?;
            let ns = t.elapsed().as_nanos();
            assert_eq!(
                black_box(db.read(&cancel, |s| Ok((
                    s.reachability_info().unwrap(),
                    s.opening_count(&all, &start)?,
                    s.opening_count(&all, &e4)?
                )))?),
                expected
            );
            if pair != 0 || j != 0 {
                print!(",");
            }
            print!("{{\"workers\":{w},\"pair\":{pair},\"ns\":{ns}}}");
        }
    }
    println!("]}}");
    Ok(())
}
