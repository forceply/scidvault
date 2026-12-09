//! Cross-revision SI5 session diagnostics; no external search equivalence claim.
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
#[path = "../src/driver5.rs"]
mod driver5;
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
#[path = "../src/source5.rs"]
mod source5;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    MoveNumbering,
    metadata::{DateRange, PartialDate, PlayerSide, RatingKind, TextField},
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
    let limits = source5::Limits::default();
    let source = source5::Source::open(&path, limits, codec::TextEncoding::Utf8, None)?;
    let event = source.read(None, |s| {
        let h = s.row(0).ok_or(codec::Error::InvalidIndex)?;
        let raw = s
            .names()
            .get(1, h.ids()[2])
            .ok_or(codec::Error::InvalidName)?;
        Ok(std::str::from_utf8(raw)
            .map_err(|_| codec::Error::InvalidName)?
            .to_owned())
    })?;
    drop(source);
    let cancel = Cancel::default();
    let db = driver5::Database5::open(&path, limits, codec::TextEncoding::Utf8, &cancel)?;
    let prepared = std::env::args_os().skip(2).any(|s| s == "--prepared");
    let mut preparation = None;
    if prepared {
        let t = Instant::now();
        let info = db.read(&cancel, |s| {
            s.prepare_reachability(1 << 20)?;
            Ok(s.reachability_info().expect("successful preparation"))
        })?;
        preparation = Some((t.elapsed().as_nanos(), info.0, info.1));
    }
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
    let range = DateRange {
        from: Some(PartialDate {
            year: 1990,
            month: None,
            day: None,
        }),
        to: Some(PartialDate {
            year: 2020,
            month: None,
            day: None,
        }),
    };
    let date = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(range))));
    let event_date = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::EventDate(
        range,
    ))));
    let elo = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
        side: PlayerSide::White,
        kind: RatingKind::ELO,
        min: Some(1800),
        max: Some(2400),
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
    let t = Instant::now();
    let dates = db.read(&cancel, |s| s.query_count(&date))?;
    let dates_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let event_dates = db.read(&cancel, |s| s.query_count(&event_date))?;
    let event_dates_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let elos = db.read(&cancel, |s| s.query_count(&elo))?;
    let elos_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let date_opening = db.read(&cancel, |s| s.opening_count(&date, &target))?;
    let date_opening_ns = t.elapsed().as_nanos();
    assert!(date_opening <= opening && date_opening <= dates);
    assert_eq!(exact, opening);
    assert_eq!(stats.total, opening);
    // Stable textual evidence excludes handle-local snapshot/cursors.
    let signature = format!(
        "{exact}|{opening}|{event_count}|{dates}|{event_dates}|{elos}|{date_opening}|{:?}|{:?}|{:?}|{}|{}",
        stats.continuations,
        rows.rows,
        exact_first.ids,
        rows.page.next.is_some(),
        exact_first.next.is_some()
    );
    let digest = signature.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    let preparation_json = preparation.map_or_else(
        || "null".to_owned(),
        |(elapsed, certified, bytes)| {
            format!(
                "{{\"elapsed_ns\":{elapsed},\"certified\":{certified},\"retained_bytes\":{bytes}}}"
            )
        },
    );
    println!(
        "{{\"digest\":{digest},\"matches\":{exact},\"event_count\":{event_count},\"exact_count_ns\":{exact_ns},\"opening_count_ns\":{opening_ns},\"opening_statistics_ns\":{stats_ns},\"opening_first_ns\":{rows_ns},\"metadata_count_ns\":{event_ns},\"exact_first_ns\":{first_ns},\"date_count_ns\":{dates_ns},\"event_date_count_ns\":{event_dates_ns},\"elo_count_ns\":{elos_ns},\"date_opening_count_ns\":{date_opening_ns},\"preparation\":{preparation_json}}}"
    );
    Ok(())
}
