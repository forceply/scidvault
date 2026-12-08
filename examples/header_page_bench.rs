//! Matched ordered page/count benchmark against generic ChessDB collection.
#[allow(dead_code)]
#[path = "../src/annotations.rs"]
mod annotations;
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/native_pages.rs"]
mod native_pages;
#[allow(dead_code)]
#[path = "../src/postings.rs"]
mod postings;
#[allow(dead_code)]
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    GameId,
    metadata::{DateRange, PartialDate, TextField},
    query::{Cancellation, Expr, MetadataAtom, Page, PageRequest, Query, RecordAtom, Snapshot},
    text::TextMatch,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn reference(
    index: &codec::Index<'_>,
    names: &codec::Names,
    snapshot: Snapshot,
    query: &Query,
    request: &PageRequest,
) -> Result<Page, Box<dyn std::error::Error>> {
    let plan = search::compile_reference(query)?;
    let mut executor = search::Executor::shared(&plan);
    let mut collector = PageCollector::new(snapshot, query, request)?;
    let start = collector
        .ordered_resume_after()
        .map_or(0, |id| id.0 as usize + 1);
    for id in start..index.len() {
        let h = index.view(id).ok_or("header")?;
        if executor.matches(
            GameId(id as u64),
            h,
            names,
            || panic!("header query touched body"),
            Cancellation::default(),
        )? {
            collector.push(
                GameId(id as u64),
                &metadata_projection::HeaderView::new(h, names),
            )?;
        }
        if collector.ordered_id_complete() {
            break;
        }
    }
    Ok(collector.finish())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let index_bytes = std::fs::read(&path)?;
    let index = codec::Index::parse(&index_bytes)?;
    let names = codec::Names::parse(&std::fs::read(path.with_extension("sn4"))?)?;
    let snapshot = Snapshot {
        source: [7; 16],
        generation: 1,
    };
    let mut engine = native_pages::HeaderEngine::new(&index, &names, snapshot);
    let build_start = Instant::now();
    engine.build_postings(512 << 20, Cancellation::default())?;
    let build_ns = build_start.elapsed().as_nanos();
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
    let mut queries = vec![(
        "date",
        Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(range)))),
    )];
    if let Some(h) = index.view(0) {
        let [w, _, e, _, _] = h.name_ids();
        for (kind, field, id) in [(0, TextField::White, w), (1, TextField::Event, e)] {
            let value = std::str::from_utf8(names.get(kind, id).ok_or("name")?)?.to_owned();
            if let Some(ids) = postings::resolve(&names, kind, &value, TextMatch::Exact)?
                && ids.len() == 1
            {
                let atom = |field| {
                    Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                        field,
                        value: value.clone(),
                        mode: TextMatch::Exact,
                    }))
                };
                queries.push((
                    if kind == 0 { "player" } else { "event" },
                    Query::new(if kind == 0 {
                        atom(TextField::White).or(atom(TextField::Black))
                    } else {
                        atom(field)
                    }),
                ));
            }
        }
    }
    if let Some(h) = index.view(0) {
        let [w, b, e, _, _] = h.name_ids();
        let make = |kind: usize, id: u32, field: TextField| -> Option<Expr<RecordAtom>> {
            let value = names.text(kind, id)?.to_owned();
            if value.is_empty() || value == "?" {
                return None;
            }
            if postings::resolve(&names, kind, &value, TextMatch::Exact)
                .ok()??
                .len()
                != 1
            {
                return None;
            }
            let atom = |field| {
                Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                    field,
                    value: value.clone(),
                    mode: TextMatch::Exact,
                }))
            };
            Some(if kind == 0 {
                atom(TextField::White).or(atom(TextField::Black))
            } else {
                atom(field)
            })
        };
        if let (Some(a), Some(b)) = (make(0, w, TextField::White), make(0, b, TextField::Black)) {
            queries.push(("both-players", Query::new(a.and(b))));
        }
        if let (Some(a), Some(e)) = (make(0, w, TextField::White), make(1, e, TextField::Event)) {
            queries.push(("player-event", Query::new(a.and(e))));
        }
    }
    println!(
        "{{\"records\":{},\"accelerator_build_ns\":{},\"accelerator_bytes\":{},\"workloads\":[",
        index.len(),
        build_ns,
        engine.accelerator_bytes()
    );
    let mut printed = false;
    for (name, query) in &queries {
        // Prove complete enumeration and whole-selection counts on real
        // rows before comparing only count-free first/resumed pages.
        let mut request = PageRequest::new(97)?;
        let mut total = 0;
        loop {
            let p = engine
                .page(query, &request, Cancellation::default())?
                .ok_or("native page unavailable")?;
            assert_eq!(p, reference(&index, &names, snapshot, query, &request)?);
            total += p.ids.len();
            let Some(next) = p.next else {
                break;
            };
            request = PageRequest::new(97)?.after(next);
        }
        let first = PageRequest::new(25)?;
        let first_page = engine
            .page(query, &first, Cancellation::default())?
            .unwrap();
        let mut requests = vec![("first", first), ("count", PageRequest::count_only())];
        if let Some(next) = first_page.next {
            requests.push(("resumed", PageRequest::new(25)?.after(next)));
        }
        for (kind, request) in requests {
            let a = engine
                .page(query, &request, Cancellation::default())?
                .unwrap();
            let b = reference(&index, &names, snapshot, query, &request)?;
            assert_eq!(a, b);
            if request.is_count_only() {
                assert_eq!(a.exact_total, Some(total as u64));
            }
            if printed {
                println!(",");
            }
            printed = true;
            print!(
                "{{\"query\":\"{name}\",\"operation\":\"{kind}\",\"total\":{total},\"samples\":["
            );
            for pair in 0..31 {
                for k in 0..2 {
                    let native = (pair + k) % 2 == 0;
                    let now = Instant::now();
                    let result = if native {
                        engine
                            .page(query, &request, Cancellation::default())?
                            .unwrap()
                    } else {
                        reference(&index, &names, snapshot, query, &request)?
                    };
                    let ns = now.elapsed().as_nanos();
                    black_box(&result);
                    assert_eq!(result, a);
                    if pair != 0 || k != 0 {
                        print!(",");
                    }
                    print!(
                        "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                        if native { "native" } else { "reference" }
                    );
                }
            }
            print!("]}}");
        }
    }
    // Compare unprepared event count with the reference; both arms
    // include their query preparation. Only applicable for bounded
    // dictionary cardinality and unambiguous native resolution.
    if let Some((_, query)) = queries.iter().find(|(name, _)| *name == "event") {
        let plain = native_pages::HeaderEngine::new(&index, &names, snapshot);
        let req = PageRequest::count_only();
        if let Some(expected) = plain.page(query, &req, Cancellation::default())? {
            assert_eq!(expected, reference(&index, &names, snapshot, query, &req)?);
            if printed {
                println!(",");
            }
            print!(
                "{{\"query\":\"event-unprepared\",\"operation\":\"count\",\"total\":{},\"samples\":[",
                expected.exact_total.unwrap()
            );
            for pair in 0..31 {
                for k in 0..2 {
                    let native = (pair + k) % 2 == 0;
                    let t = Instant::now();
                    let got = if native {
                        plain.page(query, &req, Cancellation::default())?.unwrap()
                    } else {
                        reference(&index, &names, snapshot, query, &req)?
                    };
                    let ns = t.elapsed().as_nanos();
                    assert_eq!(black_box(got), expected);
                    if pair != 0 || k != 0 {
                        print!(",");
                    }
                    print!(
                        "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                        if native { "native" } else { "reference" }
                    );
                }
            }
            print!("]}}");
        }
    }
    println!("]}}");
    Ok(())
}

use chessdb_exec::query::PageCollector;
