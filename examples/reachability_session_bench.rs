//! Prepared exact-position and opening queries through actual scoped driver sessions.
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
        BoardAtom, Cancellation, ExactPosition, Expr, PageRequest, PositionSearch, Query,
        QueryPages, RecordAtom, VariationScope, Window,
    },
    read::{
        Database as DatabaseContract, OpeningCount, OpeningRows, OpeningStatistics, SearchCount,
    },
    record::Cancel,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let limits = source::Limits {
        index_bytes: 512 << 20,
        name_bytes: 512 << 20,
    };
    let plain = driver::Database::open(&path, limits)?;
    let prepared = driver::Database::open(&path, limits)?;
    let cancel = Cancel::default();
    let t = Instant::now();
    prepared.read(&cancel, |s| s.prepare_reachability(64 << 20))?;
    let build = t.elapsed().as_nanos();
    let (certified, bytes) = prepared.read(&cancel, |s| Ok(s.reachability_info().unwrap()))?;
    print!("{{\"certified\":{certified},\"bytes\":{bytes},\"build_ns\":{build},\"workloads\":[");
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
    let all = Query::new(Expr::True);
    let page = PageRequest::new(25)?;
    let mut first = true;
    for (label, b) in targets {
        let target = ExactPosition::from_board(&b);
        let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
            Expr::atom(BoardAtom::Exact(target.clone())),
            Window::new(
                1,
                u16::MAX,
                1,
                MoveNumbering::Relative,
                VariationScope::Mainline,
            )?,
        )?)));
        let expected = plain.read(&cancel, |s| s.query_count(&q))?;
        assert_eq!(expected, prepared.read(&cancel, |s| s.query_count(&q))?);
        let a = plain.read(&cancel, |s| s.page(&q, &page, Cancellation::default()))?;
        let b = prepared.read(&cancel, |s| s.page(&q, &page, Cancellation::default()))?;
        assert_eq!(a.ids, b.ids);
        assert_eq!(a.next.is_some(), b.next.is_some());
        let a = plain.read(&cancel, |s| s.opening_statistics(&all, &target))?;
        let b = prepared.read(&cancel, |s| s.opening_statistics(&all, &target))?;
        assert_eq!(a.total, b.total);
        assert_eq!(a.continuations, b.continuations);
        let a = plain.read(&cancel, |s| s.opening_rows(&all, &target, &page))?;
        let b = prepared.read(&cancel, |s| s.opening_rows(&all, &target, &page))?;
        assert_eq!(a.rows, b.rows);
        assert_eq!(a.page.next.is_some(), b.page.next.is_some());
        for op in ["exact-count", "exact-first", "opening-count"] {
            if !first {
                print!(",");
            }
            first = false;
            print!(
                "{{\"target\":\"{label}\",\"operation\":\"{op}\",\"matches\":{expected},\"samples\":["
            );
            for pair in 0..11 {
                for j in 0..2 {
                    let fast = (pair + j) % 2 == 0;
                    let db = if fast { &prepared } else { &plain };
                    let t = Instant::now();
                    match op {
                        "exact-count" => assert_eq!(
                            black_box(db.read(&cancel, |s| s.query_count(&q))?),
                            expected
                        ),
                        "exact-first" => {
                            black_box(
                                db.read(&cancel, |s| s.page(&q, &page, Cancellation::default()))?,
                            );
                        }
                        _ => assert_eq!(
                            black_box(db.read(&cancel, |s| s.opening_count(&all, &target))?),
                            expected
                        ),
                    }
                    let ns = t.elapsed().as_nanos();
                    if pair != 0 || j != 0 {
                        print!(",");
                    }
                    print!(
                        "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                        if fast { "prepared" } else { "plain" }
                    );
                }
            }
            print!("]}}");
        }
    }
    println!("]}}");
    Ok(())
}
