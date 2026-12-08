//! Paired membership comparison; reference retains real branch paths.
//! Both use the same pinned ChessDB compiled matcher and strict decoder.
#[allow(dead_code)]
#[path = "../src/annotations.rs"]
mod annotations;
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "support/annotation_path_reference.rs"]
mod reference;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    annotation::{Criterion, Kind, Predicate, Scope},
    query::{Cancellation, Truth},
    text::TextMatch,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let data = std::fs::read(&path)?;
    let index = codec::Index::parse(&data)?;
    let games = std::fs::read(path.with_extension("sg4"))?;
    let text = |s: &str| Criterion::Text {
        value: s.into(),
        mode: TextMatch::Contains,
    };
    let p = [
        Predicate::new(Scope::Any, Criterion::Kind(Kind::Text)),
        Predicate::new(Scope::Initial, text("café")),
        Predicate::new(Scope::VariationMove, Criterion::Symbol(3)),
        Predicate::new(Scope::MainlineMove, Criterion::Symbol(14)),
        Predicate::new(Scope::Any, text("zz-unlikely-token")),
        Predicate::new(Scope::VariationMove, text("branch")),
        Predicate::new(Scope::MainlineMove, Criterion::WholeWord("move".into())),
    ];
    let compiled = p.iter().map(Compiled::new).collect::<Result<Vec<_>, _>>()?;
    println!("{{\"records\":{},\"workloads\":[", index.len());
    for (workload, ps) in [
        vec![&compiled[0]],
        vec![&compiled[4]],
        compiled.iter().collect(),
    ]
    .into_iter()
    .enumerate()
    {
        let mut native = annotations::Scratch::default();
        let mut reference = reference::Scratch::default();
        let mut scans = vec![];
        let mut results = vec![];
        let mut evaluate = |body: &[u8], native_mode: bool| {
            let status = if native_mode {
                native.scan(
                    body,
                    codec::TextEncoding::Utf8,
                    &ps,
                    &mut scans,
                    &mut results,
                    Cancellation::default(),
                )
            } else {
                reference.scan(
                    body,
                    codec::TextEncoding::Utf8,
                    &ps,
                    &mut scans,
                    &mut results,
                    Cancellation::default(),
                )
            };
            status.map(|_| {
                results.iter().enumerate().fold(0u64, |acc, (i, r)| {
                    acc | match r {
                        Ok(Truth::Yes) => 1 << (i * 2),
                        Ok(Truth::Unknown) => 2 << (i * 2),
                        Ok(Truth::No) => 0,
                        Err(_) => 3 << (i * 2),
                    }
                })
            })
        };
        let mut errors = 0;
        let mut checksum = 0u64;
        for id in 0..index.len() {
            let body = index.record(id, &games)?;
            let a = evaluate(body, false);
            let b = evaluate(body, true);
            assert_eq!(a, b, "record {id} workload {workload}");
            match a {
                Ok(v) => checksum = checksum.wrapping_add(v.wrapping_mul(id as u64 + 1)),
                Err(_) => errors += 1,
            }
        }
        if workload > 0 {
            println!(",");
        }
        println!(
            "{{\"workload\":\"{}\",\"errors\":{errors},\"checksum\":{checksum},\"samples\":[",
            ["any-text", "absent-text", "mixed-scopes"][workload]
        );
        for pair in 0..21 {
            for j in 0..2 {
                let mode = (pair + j) % 2 == 0;
                let start = Instant::now();
                let mut sum = 0u64;
                let mut failed = 0;
                for id in 0..index.len() {
                    match evaluate(black_box(index.record(id, &games)?), mode) {
                        Ok(v) => sum = sum.wrapping_add(v.wrapping_mul(id as u64 + 1)),
                        Err(_) => failed += 1,
                    }
                }
                let ns = start.elapsed().as_nanos();
                black_box(sum);
                assert_eq!((sum, failed), (checksum, errors));
                if pair != 0 || j != 0 {
                    println!(",");
                }
                print!(
                    "{{\"pair\":{pair},\"mode\":\"{}\",\"ns\":{ns}}}",
                    if mode { "compact" } else { "path-reference" }
                );
            }
        }
        println!("]}}");
    }
    println!("]}}");
    Ok(())
}

use chessdb_exec::annotation::Compiled;
