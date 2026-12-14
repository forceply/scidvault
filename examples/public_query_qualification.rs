//! Public exported API only. One workload per process; independent membership audit.
use chessdb::query::QueryPages;
use chessdb::{
    MoveNumbering,
    material::{Count, MaterialCondition, SideMaterial},
    metadata::{DateRange, PartialDate, PlayerSide, RatingKind},
    query::{
        BoardAtom, Cancellation, ExactPosition, Expr, MetadataAtom, PageRequest, PositionSearch,
        Query, RecordAtom, VariationScope, Window,
    },
    read::{Database as _, OpeningCount, OpeningRows, OpeningStatistics, SearchCount},
    record::{Cancel, Error},
};
use scidvault::{Database, Options};
use std::{hint::black_box, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let name = args
        .next()
        .ok_or("workload")?
        .into_string()
        .map_err(|_| "workload UTF8")?;
    let mode = args
        .next()
        .ok_or("mode")?
        .into_string()
        .map_err(|_| "mode UTF8")?;
    let root = ExactPosition::from_board(&gigachess::Board::startpos());
    let e4 = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    )?);
    let sparse =
        ExactPosition::from_board(&gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1")?);
    let exists = |atom| -> Result<_, chessdb::query::QueryError> {
        Ok(Expr::atom(RecordAtom::Exists(PositionSearch::new(
            Expr::atom(atom),
            Window::new(
                1,
                u16::MAX,
                1,
                MoveNumbering::Relative,
                VariationScope::Mainline,
            )?,
        )?)))
    };
    let material = MaterialCondition {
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
    let mut mirror = material.clone();
    mirror.black.queens = Some(Count::exactly(1));
    mirror.ignore_colours = true;
    let mat = exists(BoardAtom::Material(material))?;
    let position = exists(BoardAtom::Exact(e4.clone()))?;
    let elo = Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
        side: PlayerSide::White,
        kind: RatingKind::ELO,
        min: Some(1800),
        max: Some(2400),
    }));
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
    let date = Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(range)));
    let q = Query::new(match name.as_str() {
        "root" => exists(BoardAtom::Exact(root))?,
        "e4" => position.clone(),
        "sparse" => exists(BoardAtom::Exact(sparse))?,
        "material" => mat.clone(),
        "mirror" => exists(BoardAtom::Material(mirror))?,
        "combined" => position.clone().and(mat.clone()),
        "boolean" => position.or(mat.negate()).and(elo.clone()),
        "elo" => elo,
        "date" => date.clone(),
        "event-date" => Expr::atom(RecordAtom::Metadata(MetadataAtom::EventDate(range))),
        "date-opening" => date,
        "opening" | "opening-stats" | "opening-first" => Expr::True,
        _ => return Err("unknown workload".into()),
    });
    let opening = name.contains("opening");
    let cancel = Cancel::default();
    let t = Instant::now();
    let db = Database::open(&path, Options::default(), &cancel)?;
    let open_ns = t.elapsed().as_nanos();
    if mode == "audit" {
        db.read(&cancel, |s| {
            let count = if opening {
                s.opening_count(&q, &e4)?
            } else {
                s.query_count(&q)?
            };
            let mut req = PageRequest::new(1000)?.with_total();
            let mut n = 0u64;
            let mut previous = None;
            loop {
                let (ids, next, total) = if opening {
                    let r = s.opening_rows(&q, &e4, &req)?;
                    for row in &r.rows {
                        println!("ROW\t{}\t{}\t{:?}", row.id.0, row.ply, row.next);
                    }
                    (r.page.ids, r.page.next, r.page.exact_total)
                } else {
                    let r = s.page(&q, &req, Cancellation::default())?;
                    (r.ids, r.next, r.exact_total)
                };
                assert_eq!(total, Some(count));
                for id in ids {
                    assert!(previous.is_none_or(|p| p < id.0));
                    println!("ID\t{}", id.0);
                    previous = Some(id.0);
                    n += 1;
                }
                if let Some(c) = next {
                    req = PageRequest::new(1000)?.after(c).with_total();
                } else {
                    break;
                }
            }
            assert_eq!(n, count);
            if opening {
                let stats = s.opening_statistics(&q, &e4)?;
                assert_eq!(stats.total, count);
                println!("STATS\t{:?}", stats.continuations);
            } else {
                let stop = || true;
                assert_eq!(
                    s.page(&q, &PageRequest::new(1)?, Cancellation(Some(&stop)))
                        .unwrap_err(),
                    Error::Cancelled
                );
            }
            println!("COUNT\t{count}");
            Ok(())
        })?;
        let stopped = Cancel::default();
        stopped.cancel();
        assert_eq!(
            db.read(&stopped, |s| {
                if opening {
                    s.opening_count(&q, &e4)
                } else {
                    s.query_count(&q)
                }
            }),
            Err(Error::Cancelled)
        );
        return Ok(());
    }
    assert_eq!(mode, "time");
    // Keep witness formatting and equality checks outside the timed API call.
    #[derive(PartialEq, Eq)]
    enum Output {
        Count(u64),
        Statistics(
            u64,
            std::collections::BTreeMap<Option<u16>, chessdb::query::ExplorerStats>,
        ),
        Rows(Vec<chessdb::query::ExplorerRow>),
    }
    impl Output {
        fn signature(&self) -> String {
            match self {
                Self::Count(n) => n.to_string(),
                Self::Statistics(n, stats) => format!("{n}|{stats:?}"),
                Self::Rows(rows) => format!("{rows:?}"),
            }
        }
    }
    let run = || -> Result<Output, Error> {
        db.read(&cancel, |s| {
            Ok(match name.as_str() {
                "opening-stats" => {
                    let r = s.opening_statistics(&q, &e4)?;
                    Output::Statistics(r.total, r.continuations)
                }
                "opening-first" => {
                    Output::Rows(s.opening_rows(&q, &e4, &PageRequest::new(25)?)?.rows)
                }
                _ if opening => Output::Count(s.opening_count(&q, &e4)?),
                _ => Output::Count(s.query_count(&q)?),
            })
        })
    };
    let t = Instant::now();
    let first = black_box(run()?);
    let first_ns = t.elapsed().as_nanos();
    let signature = first.signature();
    for _ in 0..3 {
        let t = Instant::now();
        let value = black_box(run()?);
        let ns = t.elapsed().as_nanos();
        assert!(first == value);
        println!("{open_ns}\t{first_ns}\t{ns}\t{signature}");
    }
    Ok(())
}
