//! Native packed date vs independently usable shared primitive vs reference
//! execution. Same binary, rotating paired complete scans, checked truth.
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
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    GameId,
    metadata::{CompiledDateRange, DateRange, MetadataView, PartialDate},
    query::{Cancellation, Expr, MetadataAtom, Query, RecordAtom, Truth},
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let raw = std::fs::read(&file)?;
    let index = codec::Index::parse(&raw)?;
    let names = codec::Names::parse(&std::fs::read(file.with_extension("sn4"))?)?;
    // Broad real-world date range covering decades, partial dates and
    // absent dates. Also check event dates and negated date predicates.
    let range = DateRange {
        from: Some(PartialDate {
            year: 1990,
            month: Some(1),
            day: None,
        }),
        to: Some(PartialDate {
            year: 2020,
            month: None,
            day: None,
        }),
    };
    let compiled = CompiledDateRange::new(range)?;
    print!("{{\"records\":{},\"workloads\":[", index.len());
    for (workload, (event, negate)) in [(false, false), (true, false), (false, true)]
        .into_iter()
        .enumerate()
    {
        let atom = Expr::atom(RecordAtom::Metadata(if event {
            MetadataAtom::EventDate(range)
        } else {
            MetadataAtom::Date(range)
        }));
        let q = Query::new(if negate { atom.negate() } else { atom });
        let plan = search::compile(&q)?;
        let date = search::DateSelection::compile(&q)?.ok_or("date shape")?;
        let mut shared = search::Executor::shared(&plan);
        let mut automatic = search::Executor::new(&plan);
        let mut run = |id: usize, mode: usize| -> chessdb::query::Result<bool> {
            let h = black_box(index.view(id).unwrap());
            match mode {
                0 => shared.matches(
                    GameId(id as u64),
                    h,
                    &names,
                    || panic!("date touched body"),
                    Cancellation::default(),
                ),
                1 => automatic.matches(
                    GameId(id as u64),
                    h,
                    &names,
                    || panic!("date touched body"),
                    Cancellation::default(),
                ),
                2 => {
                    let view = metadata_projection::HeaderView::new(h, &names);
                    if h.flags() & 8 != 0 {
                        return Ok(false);
                    }
                    let truth = compiled.evaluate(if event {
                        MetadataView::event_date(&view)
                    } else {
                        view.date()
                    })?;
                    Ok((if negate { truth.negate() } else { truth }) == Truth::Yes)
                }
                _ => date.evaluate(h),
            }
        };
        let mut matches = 0;
        let mut errors = 0;
        for id in 0..index.len() {
            let a = run(id, 0);
            for m in 1..4 {
                assert_eq!(a, run(id, m), "record {id} mode {m}");
            }
            match a {
                Ok(true) => matches += 1,
                Ok(false) => {}
                Err(_) => errors += 1,
            }
        }
        let iterations = (200_000 / index.len().max(1)).max(1);
        if workload > 0 {
            print!(",");
        }
        print!(
            "{{\"event\":{event},\"negated\":{negate},\"matches\":{matches},\"errors\":{errors},\"iterations\":{iterations},\"samples\":["
        );
        for pair in 0..20 {
            for j in 0..4 {
                let mode = (if pair % 2 == 0 {
                    j + pair
                } else {
                    3 - j + pair
                }) % 4;
                let start = Instant::now();
                let mut checksum = 0u64;
                for _ in 0..iterations {
                    for id in 0..index.len() {
                        match run(id, mode) {
                            Ok(true) => checksum = checksum.wrapping_add(id as u64 + 1),
                            Ok(false) => {}
                            Err(_) => checksum = checksum.wrapping_add(1 << 32),
                        }
                    }
                }
                let ns = start.elapsed().as_nanos();
                black_box(checksum);
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!(
                    "{{\"pair\":{pair},\"mode\":\"{}\",\"ns\":{ns},\"checksum\":{checksum}}}",
                    [
                        "reference",
                        "automatic",
                        "typed-primitive",
                        "packed-primitive"
                    ][mode]
                );
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
