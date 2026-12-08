//! Fresh scoped session per request; same immutable database across pages.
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
    query::{Cancellation, Expr, MetadataAtom, PageRequest, Query, QueryPages, RecordAtom},
    read::Database as DatabaseContract,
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
    let names = source::Source::open(&path, limits)?;
    let event = names
        .read(|s| {
            let h = s.header(0).ok_or(codec::Error::InvalidIndex)?;
            Ok(s.names().text(1, h.name_ids()[2]).map(str::to_owned))
        })?
        .ok_or("event name")?;
    let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
        field: TextField::Event,
        value: event,
        mode: TextMatch::Exact,
    })));
    drop(names);
    let plain = driver::Database::open(&path, limits)?;
    let accelerated = driver::Database::open(&path, limits)?;
    let cancel = Cancel::default();
    let t = Instant::now();
    accelerated.read(&cancel, |s| s.prepare_postings(512 << 20))?;
    let build_ns = t.elapsed().as_nanos();
    let bytes = accelerated.read(&cancel, |s| Ok(s.accelerator_bytes()))?;
    assert!(bytes > 0);
    let mut first = true;
    print!("{{\"accelerator_build_ns\":{build_ns},\"accelerator_bytes\":{bytes},\"workloads\":[");
    for (label, request) in [
        ("first", PageRequest::new(25)?),
        ("count", PageRequest::count_only()),
    ] {
        let expected = plain.read(&cancel, |s| s.page(&q, &request, Cancellation::default()))?;
        let actual =
            accelerated.read(&cancel, |s| s.page(&q, &request, Cancellation::default()))?;
        assert_eq!(actual.ids, expected.ids);
        assert_eq!(actual.exact_total, expected.exact_total);
        assert_eq!(actual.next.is_some(), expected.next.is_some());
        if !first {
            print!(",");
        }
        first = false;
        print!(
            "{{\"workload\":\"{label}\",\"returned\":{},\"total\":{},\"samples\":[",
            actual.ids.len(),
            actual.exact_total.map_or("null".into(), |v| v.to_string())
        );
        for pair in 0..31 {
            for j in 0..2 {
                let native = (pair + j) % 2 == 0;
                let db = if native { &accelerated } else { &plain };
                let t = Instant::now();
                let result = db.read(&cancel, |s| s.page(&q, &request, Cancellation::default()))?;
                let ns = t.elapsed().as_nanos();
                black_box(&result);
                assert_eq!(result.ids, expected.ids);
                assert_eq!(result.exact_total, expected.exact_total);
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!(
                    "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                    if native { "cached" } else { "unprepared" }
                );
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
