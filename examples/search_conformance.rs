//! Independent query-oracle adapter. Outputs only ordinal and result bitmask.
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
    material::{Count, MaterialCondition},
    query::{
        BoardAtom, Cancellation, ExactPosition, Expr, PositionSearch, Query, RecordAtom,
        VariationScope, Window,
    },
};
use gigachess::{Color, Role};
use std::{
    io::{self, BufWriter, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = PathBuf::from(std::env::args_os().nth(1).ok_or("SCID index")?);
    let raw = std::fs::read(&file)?;
    let index = codec::Index::parse(&raw)?;
    let names = codec::Names::parse(&std::fs::read(file.with_extension("sn4"))?)?;
    let games = std::fs::read(file.with_extension("sg4"))?;
    use VariationScope::{AllVariations, Mainline};
    let e4 = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let d4 = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let exists = |atom, scope, first, last, len, numbering| {
        Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(atom),
                Window::new(first, last, len, numbering, scope).unwrap(),
            )
            .unwrap(),
        ))
    };
    let ex = |target, scope| {
        exists(
            BoardAtom::Exact(target),
            scope,
            1,
            u16::MAX,
            1,
            MoveNumbering::Relative,
        )
    };
    let role = |min, max| BoardAtom::RoleCount {
        color: Color::White,
        role: Role::Queen,
        min,
        max,
    };
    let material = MaterialCondition {
        white: chessdb::material::SideMaterial {
            queens: Some(Count::exactly(0)),
            ..Default::default()
        },
        ..Default::default()
    };
    use chessdb::annotation::{Criterion, Kind, Predicate, Scope};
    let ann =
        |scope, criterion| Expr::atom(RecordAtom::Annotation(Predicate::new(scope, criterion)));
    let text = |value: &str| Criterion::Text {
        value: value.into(),
        mode: chessdb::text::TextMatch::Contains,
    };
    let q = [
        Query::new(ex(e4.clone(), Mainline)),
        Query::new(ex(e4.clone(), AllVariations)),
        Query::new(ex(d4.clone(), AllVariations)),
        Query::new(ex(d4.clone(), Mainline)),
        Query::new(ex(e4.clone(), AllVariations).and(ex(d4.clone(), AllVariations))),
        Query::new(ex(d4.clone(), AllVariations).negate()),
        Query::new(exists(
            role(0, 0),
            AllVariations,
            1,
            12,
            3,
            MoveNumbering::Relative,
        )),
        Query::new(exists(
            role(1, 1),
            AllVariations,
            1,
            10,
            4,
            MoveNumbering::Relative,
        )),
        Query::new(exists(
            BoardAtom::Material(material),
            Mainline,
            1,
            u16::MAX,
            1,
            MoveNumbering::Relative,
        )),
        Query::new(exists(role(1, 1), Mainline, 2, 3, 2, MoveNumbering::Fen)),
        Query::new(Expr::atom(RecordAtom::Terminal(
            chessdb::metadata::Ending::Mate,
        ))),
        Query::new(ann(Scope::Any, Criterion::Kind(Kind::Text))),
        Query::new(ann(Scope::Initial, text("café"))),
        Query::new(ann(Scope::VariationMove, Criterion::Symbol(3))),
        Query::new(ann(Scope::MainlineMove, Criterion::Symbol(14))),
        Query::new(
            ann(Scope::VariationMove, text("branch")).and(ann(Scope::Initial, text("start"))),
        ),
        Query::new(ann(Scope::Any, Criterion::Symbol(5)).negate()),
        Query::new(ann(Scope::Any, text("eval")).and(ex(d4, AllVariations))),
        Query::new(ann(
            Scope::MainlineMove,
            Criterion::WholeWord("move".into()),
        )),
        Query::new(
            ann(Scope::Any, Criterion::Symbol(1))
                .or(ann(Scope::VariationMove, Criterion::Symbol(5))),
        ),
    ];
    let plans = q
        .iter()
        .map(search::compile)
        .collect::<Result<Vec<_>, _>>()?;
    let mut automatic = plans.iter().map(search::Executor::new).collect::<Vec<_>>();
    let mut shared = plans
        .iter()
        .map(search::Executor::shared)
        .collect::<Vec<_>>();
    let mut out = BufWriter::new(io::stdout().lock());
    for id in 0..index.len() {
        let h = index.view(id).ok_or("header")?;
        let b = index.record(id, &games)?;
        let mut mask = 0u64;
        for i in 0..q.len() {
            let a = automatic[i].matches(
                GameId(id as u64),
                h,
                &names,
                || Ok(b),
                Cancellation::default(),
            )?;
            let s = shared[i].matches(
                GameId(id as u64),
                h,
                &names,
                || Ok(b),
                Cancellation::default(),
            )?;
            assert_eq!(a, s, "record {id} query {i}");
            if a {
                mask |= 1 << i;
            }
        }
        writeln!(out, "{id}\t{mask}")?;
    }
    out.flush()?;
    Ok(())
}
