//! Same native header scan, canonical sort keys, two bounded collectors.
//! No query planning, body reads, or owned-header work in either mode.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/ranking.rs"]
mod ranking;
use chessdb::{
    GameId,
    query::{Expr, Page, PageRequest, Query, Snapshot, Sort},
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let raw = std::fs::read(&p)?;
    let index = codec::Index::parse(&raw)?;
    let names = codec::Names::parse(&std::fs::read(
        p.with_extension(if index.version() == 400 { "sn4" } else { "sn3" }),
    )?)?;
    let snapshot = Snapshot {
        source: [5; 16],
        generation: 1,
    };
    let sorts = [
        Sort::YearAscending,
        Sort::YearDescending,
        Sort::DateAscending,
        Sort::DateDescending,
        Sort::WhiteEloDescending,
        Sort::BlackEloDescending,
        Sort::StrongestDescending,
    ];
    print!("{{\"records\":{},\"workloads\":[", index.len());
    let mut first = true;
    for sort in sorts {
        let q = Query::new(Expr::True).with_sort(sort);
        let req = PageRequest::new(25)?;
        let run = |request: &PageRequest, native: bool| -> chessdb::query::Result<Page> {
            if native {
                let mut c = ranking::Ranked::new(snapshot, &q, request, None)?;
                for i in 0..index.len() {
                    let h = index.view(i).unwrap();
                    if h.flags() & 8 != 0 {
                        continue;
                    }
                    let key = sort.key(
                        GameId(i as u64),
                        &metadata_projection::HeaderView::new(h, &names),
                    )?;
                    c.push(key, ())?;
                }
                Ok(c.finish()?.0)
            } else {
                let mut c = PageCollector::new(snapshot, &q, request)?;
                for i in 0..index.len() {
                    let h = index.view(i).unwrap();
                    if h.flags() & 8 != 0 {
                        continue;
                    }
                    c.push(
                        GameId(i as u64),
                        &metadata_projection::HeaderView::new(h, &names),
                    )?;
                }
                Ok(c.finish())
            }
        };
        let result = run(&req, true);
        assert_eq!(result, run(&req, false));
        // A malformed sort field is an explicit shared error; it is not a
        // comparable timing workload. Keep that disposition in the evidence.
        let page = match result {
            Ok(page) => page,
            Err(e) => {
                if !first {
                    print!(",");
                }
                first = false;
                print!(
                    "{{\"sort\":\"{sort:?}\",\"status\":\"identical-error\",\"error\":\"{e:?}\"}}"
                );
                continue;
            }
        };
        let mut reqs = vec![("first", req)];
        if let Some(cursor) = page.next {
            reqs.push(("resumed", PageRequest::new(25)?.after(cursor).with_total()));
        }
        for (operation, request) in reqs {
            let expected = run(&request, false)?;
            assert_eq!(run(&request, true)?, expected);
            if !first {
                print!(",");
            }
            first = false;
            print!(
                "{{\"sort\":\"{sort:?}\",\"operation\":\"{operation}\",\"status\":\"exact-parity\",\"samples\":["
            );
            for pair in 0..31 {
                for k in 0..2 {
                    let native = (pair + k) % 2 == 0;
                    let start = Instant::now();
                    let result = run(&request, native)?;
                    let ns = start.elapsed().as_nanos();
                    black_box(&result);
                    assert_eq!(result, expected);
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
