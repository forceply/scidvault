//! Independent witness qualification adapter, canonical ChessDB paths/moves2.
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
    query::{
        BoardAtom, Cancellation, Expr, PositionSearch, Projection, Query, RecordAtom,
        VariationScope, Window,
    },
};
use std::{
    io::{self, BufWriter, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let raw = std::fs::read(&path)?;
    let index = codec::Index::parse(&raw)?;
    let names = codec::Names::parse(&std::fs::read(path.with_extension("sn4"))?)?;
    let games = std::fs::read(path.with_extension("sg4"))?;
    let role = BoardAtom::RoleCount {
        color: gigachess::Color::White,
        role: gigachess::Role::Queen,
        min: 1,
        max: 1,
    };
    let exact = BoardAtom::Exact(chessdb::query::ExactPosition::from_board(
        &gigachess::fen::parse_fen("rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1")?,
    ));
    let exists = |a, length| {
        Expr::atom(RecordAtom::Exists(
            PositionSearch::new(
                Expr::atom(a),
                Window::new(
                    1,
                    5,
                    length,
                    MoveNumbering::Relative,
                    VariationScope::AllVariations,
                )
                .unwrap(),
            )
            .unwrap(),
        ))
    };
    let expr = Expr::True.or(exists(role, 2)).or(exists(exact, 1));
    let q = [
        Query::new(expr.clone()).with_projection(Projection::AllWitnesses),
        Query::new(expr).with_projection(Projection::FirstWitnessPerClause),
    ];
    let plans = q
        .iter()
        .map(search::compile)
        .collect::<Result<Vec<_>, _>>()?;
    let mut exec = plans.iter().map(search::Executor::new).collect::<Vec<_>>();
    let mut out = BufWriter::new(io::stdout().lock());
    for id in 0..index.len() {
        let h = index.view(id).ok_or("header")?;
        let body = index.record(id, &games)?;
        for (mode, e) in exec.iter_mut().enumerate() {
            let (matched, witnesses) = e.evaluate(
                GameId(id as u64),
                h,
                &names,
                || Ok(body),
                Cancellation::default(),
            )?;
            assert!(matched);
            write!(out, "{id}\t{mode}")?;
            for w in witnesses {
                assert_eq!(w.game, GameId(id as u64));
                let path = w
                    .variation
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                let next = w
                    .next
                    .map_or("-".into(), |m| gigachess::Move::from_word(m).to_string());
                write!(
                    out,
                    "\t{}:{path}:{}:{next}:{}",
                    w.clause, w.ply, w.start_ply
                )?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}
