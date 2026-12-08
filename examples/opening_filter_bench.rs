//! Prepared metadata candidate enumeration for opening operations.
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
    metadata::TextField,
    query::{ExactPosition, Expr, MetadataAtom, PageRequest, Query, RecordAtom, Sort},
    read::{Database as DatabaseContract, OpeningCount, OpeningRows, OpeningStatistics},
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
    let allow_equal_errors = std::env::args().nth(3).as_deref() == Some("--allow-equal-errors");
    let encoding = match std::env::args().nth(2).as_deref() {
        None | Some("utf8") => codec::TextEncoding::Utf8,
        Some("latin1") => codec::TextEncoding::Latin1,
        _ => return Err("encoding must be utf8 or latin1".into()),
    };
    let source = source::Source::open_encoded(&path, limits, encoding)?;
    let (white, black, event) = source.read(|s| {
        let h = s.header(0).ok_or(codec::Error::InvalidIndex)?;
        let [w, b, e, _, _] = h.name_ids();
        Ok((
            s.names().text(0, w).unwrap_or("").to_owned(),
            s.names().text(0, b).unwrap_or("").to_owned(),
            s.names().text(1, e).unwrap_or("").to_owned(),
        ))
    })?;
    let atom = |field, value: &str| {
        Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
            field,
            value: value.into(),
            mode: TextMatch::Exact,
        }))
    };
    let player = |v: &str| atom(TextField::White, v).or(atom(TextField::Black, v));
    let mut queries = vec![];
    if !white.trim().is_empty() && white != "?" {
        queries.push(("player", player(&white)));
    }
    if !event.trim().is_empty() && event != "?" {
        queries.push(("event", atom(TextField::Event, &event)));
    }
    if !white.trim().is_empty() && white != "?" && !black.trim().is_empty() && black != "?" {
        queries.push(("both-players", player(&white).and(player(&black))));
    }
    if !white.trim().is_empty() && white != "?" && !event.trim().is_empty() && event != "?" {
        queries.push((
            "player-event",
            player(&white).and(atom(TextField::Event, &event)),
        ));
    }
    drop(source);
    let plain = driver::Database::open_encoded(&path, limits, encoding)?;
    let prepared = driver::Database::open_encoded(&path, limits, encoding)?;
    let cancel = Cancel::default();
    // Both arms share the same reachability/prefix preparation. Isolate
    // metadata postings and count/row/aggregation selection work.
    for db in [&plain, &prepared] {
        db.read(&cancel, |s| s.prepare_reachability(64 << 20))?;
    }
    let t = Instant::now();
    prepared.read(&cancel, |s| s.prepare_postings(512 << 20))?;
    let build = t.elapsed().as_nanos();
    let bytes = prepared.read(&cancel, |s| Ok(s.accelerator_bytes()))?;
    print!(
        "{{\"encoding\":\"{encoding:?}\",\"postings_bytes\":{bytes},\"postings_build_ns\":{build},\"workloads\":["
    );
    let mut first = true;
    for (label, expr) in queries {
        let q = Query::new(expr);
        for (target_name, board) in [
            ("initial", gigachess::Board::startpos()),
            (
                "e4",
                gigachess::fen::parse_fen(
                    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                )?,
            ),
        ] {
            let target = ExactPosition::from_board(&board);
            let a = plain.read(&cancel, |s| s.opening_statistics(&q, &target));
            let b = prepared.read(&cancel, |s| s.opening_statistics(&q, &target));
            let (stats, got) = match (a, b) {
                (Ok(a), Ok(b)) => (a, b),
                (Err(a), Err(b)) => {
                    assert_eq!(a, b);
                    assert!(
                        allow_equal_errors,
                        "unexpected error in qualification corpus: {a:?}"
                    );
                    eprintln!("{label}/{target_name}: equal error {a:?}");
                    continue;
                }
                (a, b) => panic!("opening error parity: {a:?} != {b:?}"),
            };
            assert_eq!(got.total, stats.total);
            assert_eq!(got.continuations, stats.continuations);
            // Complete ID enumeration, ranked enumeration through 10k
            // matches, otherwise first two ranked pages; exact totals. Each handle owns its own cursor identity.
            for sort in [Sort::Id, Sort::StrongestDescending] {
                let q = q.clone().with_sort(sort);
                let enumerate = |db: &driver::Database| -> Result<Vec<_>, chessdb::record::Error> {
                    let mut request = PageRequest::new(1000)?.with_total();
                    let mut rows = Vec::new();
                    loop {
                        let result = db.read(&cancel, |s| s.opening_rows(&q, &target, &request))?;
                        assert_eq!(result.page.exact_total, Some(stats.total));
                        rows.extend(result.rows);
                        if sort != Sort::Id && stats.total > 10_000 && rows.len() >= 2000 {
                            break;
                        }
                        if let Some(next) = result.page.next {
                            request = PageRequest::new(1000)?.with_total().after(next);
                        } else {
                            break;
                        }
                    }
                    Ok(rows)
                };
                assert_eq!(enumerate(&plain)?, enumerate(&prepared)?);
            }
            let req = PageRequest::new(25)?;
            let expected = plain.read(&cancel, |s| s.opening_rows(&q, &target, &req))?;
            for op in ["count", "first", "statistics"] {
                if !first {
                    print!(",");
                }
                first = false;
                print!(
                    "{{\"filter\":\"{label}\",\"target\":\"{target_name}\",\"operation\":\"{op}\",\"matches\":{},\"samples\":[",
                    stats.total
                );
                for pair in 0..21 {
                    for j in 0..2 {
                        let fast = (pair + j) % 2 == 0;
                        let db = if fast { &prepared } else { &plain };
                        let t = Instant::now();
                        match op {
                            "count" => assert_eq!(
                                black_box(db.read(&cancel, |s| s.opening_count(&q, &target))?),
                                stats.total
                            ),
                            "first" => {
                                let got = black_box(
                                    db.read(&cancel, |s| s.opening_rows(&q, &target, &req))?,
                                );
                                assert_eq!(got.rows, expected.rows);
                                assert_eq!(got.page.next.is_some(), expected.page.next.is_some());
                            }
                            _ => {
                                let got = black_box(
                                    db.read(&cancel, |s| s.opening_statistics(&q, &target))?,
                                );
                                assert_eq!(got.total, stats.total);
                                assert_eq!(got.continuations, stats.continuations);
                            }
                        }
                        let ns = t.elapsed().as_nanos();
                        if pair != 0 || j != 0 {
                            print!(",");
                        }
                        print!(
                            "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                            if fast { "postings" } else { "scan" }
                        );
                    }
                }
                print!("]}}");
            }
        }
    }
    println!("]}}");
    Ok(())
}
