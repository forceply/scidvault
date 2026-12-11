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
    metadata::{DateRange, PartialDate, PlayerSide, RatingKind, TextField},
    query::{Expr, MetadataAtom, Query, RecordAtom},
    read::{Database as DatabaseContract, SearchCount},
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
    let queries = [&event, &date, &event_date, &elo];
    let mut counts = [0u64; 4];
    for (i, q) in queries.iter().enumerate() {
        counts[i] = black_box(db.read(&cancel, |s| s.query_count(q))?);
    }
    let mut timings: [Vec<u128>; 4] = std::array::from_fn(|_| Vec::with_capacity(16));
    // Every process runs the same deterministic balanced rotation.
    // No position traversal precedes these counts; warmup is explicit.
    for round in 0..16 {
        for j in 0..4 {
            let i = (round + j) % 4;
            let t = Instant::now();
            let count = db.read(&cancel, |s| s.query_count(black_box(queries[i])))?;
            let ns = t.elapsed().as_nanos();
            assert_eq!(count, counts[i]);
            timings[i].push(ns);
        }
    }
    let medians: [u128; 4] = std::array::from_fn(|i| {
        timings[i].sort_unstable();
        (timings[i][7] + timings[i][8]) / 2
    });
    let tails: [u128; 4] = std::array::from_fn(|i| timings[i][15]);
    let signature = format!("{counts:?}");
    let digest = signature.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    println!(
        "{{\"digest\":{digest},\"matches\":{},\"event_count\":{},\"metadata_count_ns\":{},\"date_count_ns\":{},\"event_date_count_ns\":{},\"elo_count_ns\":{},\"metadata_max_ns\":{},\"date_max_ns\":{},\"event_date_max_ns\":{},\"elo_max_ns\":{},\"counts\":{counts:?},\"within_process_samples\":{timings:?}}}",
        counts[2],
        counts[0],
        medians[0],
        medians[1],
        medians[2],
        medians[3],
        tails[0],
        tails[1],
        tails[2],
        tails[3]
    );
    Ok(())
}
