//! Cross-revision unprepared native session latency and exact outputs.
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
    metadata::TextField,
    query::{
        BoardAtom, Cancellation, ExactPosition, Expr, MetadataAtom, PageRequest, PositionSearch,
        Query, QueryPages, RecordAtom, VariationScope, Window,
    },
    read::{
        Database as DatabaseContract, OpeningCount, OpeningRows, OpeningStatistics, SearchCount,
    },
    record::Cancel,
    text::TextMatch,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let limits = source::Limits {
        index_bytes: 512 << 20,
        name_bytes: 512 << 20,
    };
    let source = source::Source::open(&path, limits)?;
    let event = source.read(|s| {
        let h = s.header(0).ok_or(codec::Error::InvalidIndex)?;
        Ok(s.names()
            .text(1, h.name_ids()[2])
            .ok_or(codec::Error::InvalidName)?
            .to_owned())
    })?;
    drop(source);
    let db = driver::Database::open(&path, limits)?;
    let cancel = Cancel::default();
    let target = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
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
    let all = Query::new(Expr::True);
    let event = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
        field: TextField::Event,
        value: event,
        mode: TextMatch::Exact,
    })));
    let request = PageRequest::new(25)?;
    // Warm the file cache consistently, not the handle accelerators.
    black_box(db.read(&cancel, |s| s.query_count(&q))?);
    let t = Instant::now();
    let exact = db.read(&cancel, |s| s.query_count(&q))?;
    let exact_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let opening = db.read(&cancel, |s| s.opening_count(&all, &target))?;
    let opening_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let stats = db.read(&cancel, |s| s.opening_statistics(&all, &target))?;
    let stats_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let rows = db.read(&cancel, |s| s.opening_rows(&all, &target, &request))?;
    let rows_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let event_count = db.read(&cancel, |s| s.query_count(&event))?;
    let event_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let exact_first = db.read(&cancel, |s| s.page(&q, &request, Cancellation::default()))?;
    let first_ns = t.elapsed().as_nanos();
    assert_eq!(exact, opening);
    assert_eq!(stats.total, opening);
    // Stable textual evidence excludes handle-local snapshot/cursors.
    let signature = format!(
        "{exact}|{opening}|{event_count}|{:?}|{:?}|{:?}|{}|{}",
        stats.continuations,
        rows.rows,
        exact_first.ids,
        rows.page.next.is_some(),
        exact_first.next.is_some()
    );
    let digest = signature.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    println!(
        "{{\"digest\":{digest},\"matches\":{exact},\"event_count\":{event_count},\"exact_count_ns\":{exact_ns},\"opening_count_ns\":{opening_ns},\"opening_statistics_ns\":{stats_ns},\"opening_first_ns\":{rows_ns},\"metadata_count_ns\":{event_ns},\"exact_first_ns\":{first_ns}}}"
    );
    Ok(())
}
