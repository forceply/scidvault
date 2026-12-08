//! Research comparison of fused vs two-pass mixed mainline searches.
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
    GameId, MoveNumbering,
    annotation::{Criterion, Kind, Predicate, Scope},
    query::{
        BoardAtom, Cancellation, ExactPosition, Expr, PositionSearch, Query, RecordAtom,
        VariationScope, Window,
    },
    text::TextMatch,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let raw = std::fs::read(&p)?;
    let index = codec::Index::parse(&raw)?;
    let names = codec::Names::parse(&std::fs::read(p.with_extension("sn4"))?)?;
    let games = std::fs::read(p.with_extension("sg4"))?;
    let b = gigachess::Board::startpos();
    let position = Expr::atom(RecordAtom::Exists(PositionSearch::new(
        Expr::atom(BoardAtom::Exact(ExactPosition::from_board(&b))),
        Window::new(
            1,
            u16::MAX,
            1,
            MoveNumbering::Relative,
            VariationScope::Mainline,
        )?,
    )?));
    let annotation = |c| Expr::atom(RecordAtom::Annotation(Predicate::new(Scope::Any, c)));
    let text = |s: &str| {
        annotation(Criterion::Text {
            value: s.into(),
            mode: TextMatch::Contains,
        })
    };
    let tests = [
        (
            "any-text-and-position",
            annotation(Criterion::Kind(Kind::Text)).and(position.clone()),
        ),
        (
            "absent-text-and-position",
            text("unlikely-zzzzz-token").and(position.clone()),
        ),
        (
            "absent-text-or-position",
            text("unlikely-zzzzz-token").or(position.clone()),
        ),
        (
            "symbol-and-position",
            annotation(Criterion::Symbol(1)).and(position.clone()),
        ),
        (
            "negated-text-and-position",
            text("unlikely-zzzzz-token").negate().and(position.clone()),
        ),
    ];
    print!("{{\"records\":{},\"workloads\":[", index.len());
    for (i, (label, expr)) in tests.into_iter().enumerate() {
        let plan = search::compile(&Query::new(expr))?;
        let mut separate = search::Executor::new(&plan);
        let mut fused = search::Executor::fused(&plan);
        let mut matches = 0;
        let mut errors = 0;
        let mut expected = Vec::new();
        for id in 0..index.len() {
            let h = index.view(id).ok_or("header")?;
            let body = index.record(id, &games)?;
            let evaluate = |e: &mut search::Executor<'_>| {
                e.matches(
                    GameId(id as u64),
                    h,
                    &names,
                    || Ok(body),
                    Cancellation::default(),
                )
            };
            let a = evaluate(&mut separate);
            let b = evaluate(&mut fused);
            assert_eq!(a, b, "record {id}, {label}");
            matches += usize::from(a == Ok(true));
            errors += usize::from(a.is_err());
            expected.push(a);
        }
        if i > 0 {
            print!(",");
        }
        print!(
            "{{\"workload\":\"{label}\",\"matches\":{matches},\"errors\":{errors},\"samples\":["
        );
        for pair in 0..21 {
            for j in 0..2 {
                let fast = (pair + j) % 2 == 0;
                let e = if fast { &mut fused } else { &mut separate };
                let t = Instant::now();
                let mut checksum = 0u64;
                for (id, want) in expected.iter().enumerate() {
                    let h = index.view(id).ok_or("header")?;
                    let body = index.record(id, &games)?;
                    let got = e.matches(
                        GameId(id as u64),
                        h,
                        &names,
                        || Ok(body),
                        Cancellation::default(),
                    );
                    assert_eq!(&got, want);
                    if got == Ok(true) {
                        checksum = checksum.wrapping_add(id as u64 + 1);
                    }
                }
                let ns = t.elapsed().as_nanos();
                black_box(checksum);
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!(
                    "{{\"mode\":\"{}\",\"pair\":{pair},\"ns\":{ns}}}",
                    if fast { "fused" } else { "separate" }
                );
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
