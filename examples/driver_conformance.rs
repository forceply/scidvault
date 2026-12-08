//! Independent owned-record / scoped explorer diagnostic.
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
    query::{Eligibility, ExactPosition, Expr, PageRequest, Query},
    read::{
        Database as DatabaseContract, OpeningCount, OpeningRows, OpeningStatistics, RecordStream,
    },
    record::{Cancel, Error, Line},
};
use gigachess::{
    Board, Move,
    move_event::{MoveAction, MoveEvent},
};
use std::{
    io::{self, BufWriter, Write},
    path::PathBuf,
};

fn ioerr(e: io::Error) -> Error {
    Error::Io(e.to_string())
}
fn comment(out: &mut impl Write, slot: u32, text: &str) -> io::Result<()> {
    write!(out, "C\t{slot}\t")?;
    for b in text.as_bytes() {
        write!(out, "{b:02x}")?;
    }
    writeln!(out)
}
fn line(
    out: &mut impl Write,
    l: &Line,
    mut board: Board,
    depth: usize,
    slot: &mut u32,
) -> Result<(), Error> {
    for c in &l.initial_comments {
        comment(out, *slot, c).map_err(ioerr)?;
    }
    for n in &l.moves {
        assert!(n.annotation.before.is_empty());
        let mv = Move::from_word(n.word);
        let facts = MoveEvent::from_validated(&board, mv)
            .ok_or_else(|| Error::Corrupt("logical move".into()))?;
        let displayed = match facts.action {
            MoveAction::Piece {
                from,
                to,
                castle_rook: Some(_),
                ..
            } => Move::quiet(from, to),
            _ => mv,
        };
        *slot += 1;
        let here = *slot;
        writeln!(out, "M\t{here}\t{depth}\t{displayed}").map_err(ioerr)?;
        for c in &n.annotation.after {
            comment(out, here, c).map_err(ioerr)?;
        }
        for nag in &n.annotation.nags {
            writeln!(out, "N\t{here}\t{nag}").map_err(ioerr)?;
        }
        for alt in &n.alternatives {
            *slot += 1;
            writeln!(out, "V\t{}", *slot).map_err(ioerr)?;
            line(out, alt, board, depth + 1, slot)?;
            writeln!(out, "E\t{here}").map_err(ioerr)?;
        }
        board
            .play(mv)
            .map_err(|_| Error::Corrupt("logical replay".into()))?;
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next().ok_or("mode")?;
    let path = PathBuf::from(args.next().ok_or("index")?);
    let encoding = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        None | Some("utf8") => codec::TextEncoding::Utf8,
        Some("latin1") => codec::TextEncoding::Latin1,
        Some("windows1252") => codec::TextEncoding::Windows1252,
        _ => return Err("encoding".into()),
    };
    let db = driver::Database::open_encoded(
        &path,
        source::Limits {
            index_bytes: 512 << 20,
            name_bytes: 512 << 20,
        },
        encoding,
    )?;
    let mut out = BufWriter::new(io::stdout().lock());
    db.read(&Cancel::default(), |s| {
        if mode == "records" {
            s.stream_records(Eligibility::Games, |r| {
                let g = r.record.game;
                writeln!(out, "G\t{}", g.header.id.0).map_err(ioerr)?;
                for (kind, name) in [
                    g.header.white.name,
                    g.header.black.name,
                    g.header.event.name,
                    g.header.site.name,
                    g.header.round,
                ]
                .into_iter()
                .enumerate()
                {
                    write!(out, "H\t{kind}\t").map_err(ioerr)?;
                    for b in name.as_deref().unwrap_or("?").as_bytes() {
                        write!(out, "{b:02x}").map_err(ioerr)?;
                    }
                    writeln!(out).map_err(ioerr)?;
                }
                let board = g.start.board()?;
                writeln!(out, "S\t{}", board.to_fen()).map_err(ioerr)?;
                line(&mut out, &g.line, board, 0, &mut 0)?;
                Ok::<(), chessdb::record::Error>(())
            })
            .map_err(|e| match e {
                chessdb::read::VisitError::Driver(e)
                | chessdb::read::VisitError::Request(e)
                | chessdb::read::VisitError::Visitor(e) => e,
            })?;
        } else if mode == "opening" {
            let q = Query::new(Expr::True);
            for (label, fen) in [
                (
                    "start",
                    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                ),
                (
                    "e4",
                    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
                ),
                (
                    "d4",
                    "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1",
                ),
            ] {
                let board = gigachess::fen::parse_fen(fen).unwrap();
                let target = ExactPosition::from_board(&board);
                let stats = s.opening_statistics(&q, &target)?;
                assert_eq!(s.opening_count(&q, &target)?, stats.total);
                writeln!(out, "T\t{label}\t{}", stats.total).map_err(ioerr)?;
                for (word, v) in &stats.continuations {
                    writeln!(
                        out,
                        "A\t{label}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        word.map_or("-".into(), |x| x.to_string()),
                        v.count,
                        v.white_wins,
                        v.black_wins,
                        v.draws,
                        v.both_lost,
                        v.unfinished,
                        v.unscored,
                        v.rating_sum[0],
                        v.rating_sum[1],
                        v.rating_count[0],
                        v.rating_count[1]
                    )
                    .map_err(ioerr)?;
                }
                let mut req = PageRequest::new(97)?;
                let mut count = 0;
                loop {
                    let page = s.opening_rows(&q, &target, &req)?;
                    assert_eq!(
                        page.page.ids,
                        page.rows.iter().map(|r| r.id).collect::<Vec<_>>()
                    );
                    assert_eq!(page.page.exact_total, None);
                    count += page.rows.len() as u64;
                    for r in page.rows {
                        writeln!(
                            out,
                            "R\t{label}\t{}\t{}\t{}",
                            r.id.0,
                            r.ply,
                            r.next.map_or("-".into(), |x| x.to_string())
                        )
                        .map_err(ioerr)?;
                    }
                    match page.page.next {
                        Some(c) => req = PageRequest::new(97)?.after(c),
                        None => break,
                    }
                }
                assert_eq!(count, stats.total);
            }
        } else {
            return Err(Error::Invalid("mode".into()));
        }
        Ok(())
    })?;
    out.flush()?;
    Ok(())
}
