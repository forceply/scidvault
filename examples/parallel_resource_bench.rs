//! One-operation process resource and cancellation diagnostic.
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
    MoveNumbering,
    query::{
        BoardAtom, ExactPosition, Expr, PositionSearch, Query, RecordAtom, VariationScope, Window,
    },
    read::Database as DatabaseContract,
    record::{Cancel, Error},
};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let mode = std::env::args().nth(2).ok_or("mode")?;
    let workers: usize = std::env::args().nth(3).ok_or("workers")?.parse()?;
    assert!((1..=8).contains(&workers));
    let open_start = Instant::now();
    let db = driver::Database::open(
        &path,
        source::Limits {
            index_bytes: 512 << 20,
            name_bytes: 512 << 20,
        },
    )?;
    let open_ns = open_start.elapsed().as_nanos();
    let target = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
        Expr::atom(BoardAtom::Exact(target)),
        Window::new(
            1,
            u16::MAX,
            1,
            MoveNumbering::Relative,
            VariationScope::Mainline,
        )?,
    )?)));
    let cancel = Cancel::default();
    let mut count = 0;
    let mut retained = 0;
    let mut cancelled = false;
    let mut retry_ns = 0;
    let start = Instant::now();
    match mode.as_str() {
        "open" => {}
        "count" => count = db.read(&cancel, |s| s.query_count_parallel(&q, workers))?,
        "prepare" => {
            (count, retained) = db.read(&cancel, |s| {
                s.prepare_reachability_with_workers(64 << 20, workers)?;
                let (n, b) = s.reachability_info().unwrap();
                Ok((n as u64, b))
            })?;
        }
        "cancel-count" | "cancel-prepare" => {
            // Large corpus diagnostic: start with an unexpired deadline.
            // If the operation completes before cancellation this is not
            // a pass. Measure return latency separately from successful retry.
            let deadline = Instant::now() + Duration::from_millis(10);
            let token = Cancel::with_deadline(deadline);
            token.check()?;
            let result = db.read(&token, |s| {
                if mode == "cancel-count" {
                    s.query_count_parallel(&q, workers).map(|_| ())
                } else {
                    s.prepare_reachability_with_workers(64 << 20, workers)
                }
            });
            assert_eq!(result, Err(Error::Cancelled));
            cancelled = true;
        }
        _ => return Err("invalid mode".into()),
    }
    let elapsed = start.elapsed().as_nanos();
    if cancelled {
        let retry = Instant::now();
        // Publication and admission must be clean after cancelled call.
        db.read(&cancel, |s| {
            assert_eq!(s.reachability_info(), None);
            if mode == "cancel-count" {
                count = s.query_count_parallel(&q, workers)?;
            } else {
                s.prepare_reachability_with_workers(64 << 20, workers)?;
                let (n, b) = s.reachability_info().unwrap();
                count = n as u64;
                retained = b;
            }
            Ok(())
        })?;
        retry_ns = retry.elapsed().as_nanos();
    }
    println!(
        "{{\"mode\":\"{mode}\",\"workers\":{workers},\"count\":{count},\"retained_bytes\":{retained},\"open_ns\":{open_ns},\"operation_ns\":{elapsed},\"cancelled\":{cancelled},\"retry_ns\":{retry_ns},\"available_parallelism\":{}}}",
        std::thread::available_parallelism()?.get()
    );
    Ok(())
}
