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
    material::{Count, MaterialCondition, PawnFlags, SideMaterial},
    query::{BoardAtom, Expr, PositionSearch, Query, RecordAtom, VariationScope, Window},
    read::{Database as DatabaseContract, SearchCount},
    record::Cancel,
};
use std::{path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let pairs: usize = args
        .next()
        .ok_or("pairs")?
        .to_str()
        .ok_or("pairs")?
        .parse()?;
    assert!(pairs > 0);
    let cancel = Cancel::default();
    let open = || {
        driver5::Database5::open(
            &path,
            source5::Limits::default(),
            codec::TextEncoding::Utf8,
            &cancel,
        )
    };
    let a = open()?;
    let b = open()?;
    let t = Instant::now();
    let (certified, bytes) = b.read(&cancel, |s| {
        s.prepare_material(1 << 20)?;
        Ok(s.material_info().expect("successful preparation"))
    })?;
    let prep = t.elapsed().as_nanos();
    let q = |m: MaterialCondition, scope, length| -> Result<Query, chessdb::query::QueryError> {
        Ok(Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(BoardAtom::Material(m)),
                Window::new(1, u16::MAX, length, MoveNumbering::Relative, scope)?,
            )?,
        ))))
    };
    let queenless = MaterialCondition {
        white: SideMaterial {
            queens: Some(Count::exactly(0)),
            ..Default::default()
        },
        black: SideMaterial {
            queens: Some(Count::exactly(0)),
            ..Default::default()
        },
        ..Default::default()
    };
    let rookless = MaterialCondition {
        white: SideMaterial {
            rooks: Some(Count::exactly(0)),
            ..Default::default()
        },
        black: SideMaterial {
            rooks: Some(Count::exactly(0)),
            ..Default::default()
        },
        ..Default::default()
    };
    let low = MaterialCondition {
        white: SideMaterial {
            total: Some(Count { min: 1, max: 2 }),
            pawns: Some(Count { min: 0, max: 2 }),
            ..Default::default()
        },
        black: SideMaterial {
            total: Some(Count { min: 1, max: 2 }),
            pawns: Some(Count { min: 0, max: 2 }),
            ..Default::default()
        },
        ..Default::default()
    };
    let mirrored = MaterialCondition {
        white: SideMaterial {
            queens: Some(Count::exactly(0)),
            pawn_flags: PawnFlags {
                passed: Some(true),
                ..Default::default()
            },
            ..Default::default()
        },
        ignore_colours: true,
        ..Default::default()
    };
    let difference = MaterialCondition {
        black: SideMaterial {
            queens: Some(Count::exactly(1)),
            ..Default::default()
        },
        difference: true,
        ..Default::default()
    };
    let cases = [
        (
            "queenless",
            q(queenless.clone(), VariationScope::Mainline, 1)?,
        ),
        ("rookless", q(rookless, VariationScope::Mainline, 1)?),
        ("low-material", q(low, VariationScope::Mainline, 1)?),
        ("mirrored-pawn", q(mirrored, VariationScope::Mainline, 3)?),
        ("difference", q(difference, VariationScope::Mainline, 1)?),
        (
            "all-variations-fallback",
            q(queenless, VariationScope::AllVariations, 1)?,
        ),
    ];
    print!(
        "{{\"preparation_ns\":{prep},\"certified\":{certified},\"retained_bytes\":{bytes},\"workloads\":["
    );
    for (i, (label, q)) in cases.into_iter().enumerate() {
        let expected = a.read(&cancel, |s| s.query_count(&q))?;
        assert_eq!(b.read(&cancel, |s| s.query_count(&q))?, expected);
        if i != 0 {
            print!(",");
        }
        print!("{{\"workload\":\"{label}\",\"matches\":{expected},\"samples\":[");
        for pair in 0..pairs {
            for j in 0..2 {
                let prepared = (pair + j) % 2 == 1;
                let db = if prepared { &b } else { &a };
                let t = Instant::now();
                let count = db.read(&cancel, |s| s.query_count(&q))?;
                let ns = t.elapsed().as_nanos();
                assert_eq!(count, expected);
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!("{{\"pair\":{pair},\"prepared\":{prepared},\"ns\":{ns}}}");
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
