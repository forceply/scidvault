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
    query::{ExactPosition, Expr, MetadataAtom, Query, RecordAtom},
    read::{Database as DatabaseContract, OpeningCount, SearchCount},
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
    // Batch in one scoped handle to reduce timer and session-open noise.
    // Warm each path before recording; verify every repetition.
    let queries = [&event, &date, &event_date, &elo];
    let target = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let repetitions = 32usize;
    let mut counts = [0u64; 5];
    let mut elapsed = [0u128; 5];
    db.read(&cancel, |session| {
        for (i, q) in queries.iter().enumerate() {
            counts[i] = session.query_count(q)?;
        }
        for i in 0..4 {
            let t = Instant::now();
            for _ in 0..repetitions {
                assert_eq!(black_box(session.query_count(queries[i])?), counts[i]);
            }
            elapsed[i] = t.elapsed().as_nanos() / repetitions as u128;
        }
        counts[4] = session.opening_count(&date, &target)?;
        let t = Instant::now();
        // Long scans need fewer repetitions; keep the short rich path
        // well above timer resolution. Repetition count is corpus-based.
        let opening_repetitions = if counts[1] > 1000 { 3 } else { 256 };
        for _ in 0..opening_repetitions {
            assert_eq!(black_box(session.opening_count(&date, &target)?), counts[4]);
        }
        elapsed[4] = t.elapsed().as_nanos() / opening_repetitions;
        Ok(())
    })?;
    let digest = counts.iter().fold(0xcbf29ce484222325u64, |h, c| {
        (h ^ c).wrapping_mul(0x100000001b3)
    });
    println!(
        "{{\"digest\":{digest},\"matches\":{},\"event_count\":{},\"metadata_count_ns\":{},\"date_count_ns\":{},\"event_date_count_ns\":{},\"elo_count_ns\":{},\"date_opening_count_ns\":{},\"repetitions\":{repetitions}}}",
        counts[1], counts[0], elapsed[0], elapsed[1], elapsed[2], elapsed[3], elapsed[4]
    );
    Ok(())
}
