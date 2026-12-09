//! Bounded parallel exact-count replay diagnostics on a real scoped source.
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
    annotation::{Criterion, Kind, Predicate, Scope},
    material::{Count, MaterialCondition, SideMaterial},
    query::{
        BoardAtom, ExactPosition, Expr, PositionSearch, Query, RecordAtom, VariationScope, Window,
    },
    read::{Database as DatabaseContract, SearchCount},
    record::Cancel,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let limits = source5::Limits::default();
    let pairs: usize = std::env::args().nth(2).map_or(Ok(9), |v| v.parse())?;
    assert!(pairs > 0);
    let cancel = Cancel::default();
    let db = driver5::Database5::open(&path, limits, codec::TextEncoding::Utf8, &cancel)?;
    let target = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let exists = |atom, scope, length| -> Result<Expr<RecordAtom>, chessdb::query::QueryError> {
        Ok(Expr::atom(RecordAtom::Exists(PositionSearch::new(
            Expr::atom(atom),
            Window::new(1, u16::MAX, length, MoveNumbering::Relative, scope)?,
        )?)))
    };
    let exact = exists(
        BoardAtom::Exact(target.clone()),
        VariationScope::Mainline,
        1,
    )?;
    let allvar = exists(BoardAtom::Exact(target), VariationScope::AllVariations, 1)?;
    let material = exists(
        BoardAtom::Material(MaterialCondition {
            white: SideMaterial {
                queens: Some(Count::exactly(0)),
                ..Default::default()
            },
            ..Default::default()
        }),
        VariationScope::Mainline,
        1,
    )?;
    let persistence = exists(
        BoardAtom::RoleCount {
            color: gigachess::Color::White,
            role: gigachess::Role::Queen,
            min: 0,
            max: 0,
        },
        VariationScope::AllVariations,
        3,
    )?;
    let annotation = Expr::atom(RecordAtom::Annotation(Predicate::new(
        Scope::Any,
        Criterion::Kind(Kind::Text),
    )));
    let workers = [1, 2, 4, 8];
    print!(
        "{{\"available_parallelism\":{},\"window_bytes_per_worker\":1048576,\"stack_bytes_per_worker\":2097152,\"pairs\":{pairs},\"workloads\":[",
        std::thread::available_parallelism()?.get()
    );
    for (i, (label, expr)) in [
        ("exact", exact),
        ("all-variations", allvar.clone()),
        ("material", material),
        ("persistence", persistence),
        ("annotation", annotation.clone()),
        ("annotation-or-position", annotation.or(allvar)),
    ]
    .into_iter()
    .enumerate()
    {
        let q = Query::new(expr);
        let expected = db.read(&cancel, |s| s.query_count(&q))?;
        for w in workers {
            assert_eq!(
                db.read(&cancel, |s| s.query_count_parallel(&q, w))?,
                expected
            );
        }
        if i > 0 {
            print!(",");
        }
        print!("{{\"workload\":\"{label}\",\"matches\":{expected},\"samples\":[");
        for pair in 0..pairs {
            for j in 0..workers.len() {
                let w = workers[(pair + j) % workers.len()];
                let t = Instant::now();
                let count = db.read(&cancel, |s| s.query_count_parallel(&q, w))?;
                let ns = t.elapsed().as_nanos();
                assert_eq!(black_box(count), expected);
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!("{{\"workers\":{w},\"pair\":{pair},\"ns\":{ns}}}");
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
