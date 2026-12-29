use chessdb::{
    GameId,
    metadata::{DateRange, PartialDate, Score},
    profile::Profile,
    query::{
        Cancellation, ExactPosition, Expr, MetadataAtom, PageRequest, Query, QueryPages,
        RecordAtom, Sort,
    },
    read::{
        Database as _, DatabaseDriver as _, OpeningCount, OpeningPreparationLimits, OpeningRows,
        OpeningStatistics, PreparedOpeningExplorer, RecordRead, SearchCount, Session as _,
    },
    record::{
        Annotation, Cancel, Entity, Error, Fact, Game, Header, Line, Node, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
use chessdb_conformance::{GoldenOpening, GoldenPreparedOpening, check_prepared_opening};
use gigachess::{Board, Move as GigaMove, Square};
use scidvault::{Database, Driver, Family, Options, Scratch, si4_export};
use std::path::{Path, PathBuf};

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "scidvault-public-020-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    assert!(!dir.exists());
    dir
}

fn make_record(id: u64, date: PartialDate, result: Score, moves: &[GigaMove]) -> PlayableRecord {
    let game = Game {
        header: Header {
            id: GameId(id),
            white: Entity {
                id: None,
                name: Some(format!("White{id}")),
            },
            black: Entity {
                id: None,
                name: Some(format!("Black{id}")),
            },
            event: Entity {
                id: None,
                name: Some("Public020".into()),
            },
            site: Entity {
                id: None,
                name: Some("Hosted".into()),
            },
            date,
            white_elo: Fact::Value(2400 + (id as u32 % 200)),
            black_elo: Fact::Value(2350 + (id as u32 % 200)),
            result: Fact::Value(result),
            eco: None,
            round: None,
            tags: Default::default(),
            mainline_plies: moves.len() as u32,
        },
        start: Start::Standard,
        line: Line {
            initial_comments: Vec::new(),
            moves: moves
                .iter()
                .map(|m| Node {
                    word: m.word(),
                    annotation: Annotation {
                        before: Vec::new(),
                        after: Vec::new(),
                        nags: Vec::new(),
                    },
                    alternatives: Vec::new(),
                })
                .collect(),
        },
    };
    PlayableRecord {
        attributes: RecordAttributes::authored(&game).expect("attributes"),
        game,
    }
}

#[test]
fn public_si4_export_conformance_and_prepared_opening() {
    let cancel = Cancel::default();
    let dir = temp_dir("si4");
    let e4 = GigaMove::quiet(Square::from_coords(4, 1), Square::from_coords(4, 3));
    let e5 = GigaMove::quiet(Square::from_coords(4, 6), Square::from_coords(4, 4));
    let d4 = GigaMove::quiet(Square::from_coords(3, 1), Square::from_coords(3, 3));
    let d5 = GigaMove::quiet(Square::from_coords(3, 6), Square::from_coords(3, 4));
    let nf3 = GigaMove::quiet(Square::from_coords(6, 0), Square::from_coords(5, 2));

    let records = [
        make_record(
            0,
            PartialDate {
                year: 2024,
                month: Some(1),
                day: Some(10),
            },
            Score::WhiteWin,
            &[e4, e5, nf3],
        ),
        make_record(
            1,
            PartialDate {
                year: 2024,
                month: Some(6),
                day: Some(15),
            },
            Score::Draw,
            &[e4, e5],
        ),
        make_record(
            2,
            PartialDate {
                year: 2025,
                month: Some(3),
                day: Some(20),
            },
            Score::BlackWin,
            &[d4, d5],
        ),
    ];

    let report = si4_export::create_with_policy(
        &dir,
        records.iter().map(Ok),
        &cancel,
        si4_export::LossPolicy::default(),
    )
    .expect("stage SI4");
    assert_eq!(report.records, 3);

    let si4_path = dir.join("database.si4");
    let db = Driver
        .open(si4_path.clone(), Options::default(), &cancel)
        .expect("open SI4");
    let stale_db = Database::open(&si4_path, Options::default(), &cancel).expect("stale handle");
    assert_eq!(db.family(), Family::Si4);

    let start = Board::startpos();
    let target = ExactPosition::from_board(&start);
    let mut after_e4 = start;
    let _ = after_e4.play_checkered(e4);
    let mismatch_target = ExactPosition::from_board(&after_e4);
    let query = Query::new(Expr::True).with_sort(Sort::WhiteEloDescending);

    let (rows, stats) = db
        .read(&cancel, |s| {
            assert!(
                s.profiles()
                    .iter()
                    .any(|p| p.profile == Profile::PreparedOpeningExplorer)
            );
            assert_eq!(s.opening_count(&query, &target)?, 3);
            let rows = s.opening_rows(&query, &target, &PageRequest::new(10)?.with_total())?;
            let stats = s.opening_statistics(&query, &target)?;
            Ok((rows, stats))
        })
        .expect("collect golden opening");

    let golden = GoldenPreparedOpening {
        opening: GoldenOpening {
            query: &query,
            target: &target,
            rows: &rows.rows,
            continuations: &stats.continuations,
        },
        additional_sorts: &[
            Sort::Id,
            Sort::BlackEloDescending,
            Sort::StrongestDescending,
            Sort::DateAscending,
            Sort::DateDescending,
            Sort::YearAscending,
            Sort::YearDescending,
        ],
        mismatch_target: &mismatch_target,
        stale_database: Some(&stale_db),
    };
    check_prepared_opening(&db, &golden).expect("SI4 prepared opening conformance");

    // Cross-read survival on the same handle & StaleCursor on a distinct handle.
    let prepared = db
        .read(&cancel, |s| {
            s.prepare_opening(&query, &target, OpeningPreparationLimits::default())
        })
        .expect("prepare on first read");
    db.read(&cancel, |s| {
        assert_eq!(s.prepared_opening_count(&prepared)?, 3);
        Ok(())
    })
    .expect("reuse prepared across read scopes on same handle");

    let stale = stale_db.read(&cancel, |s| s.prepared_opening_count(&prepared));
    assert!(matches!(stale, Err(Error::StaleCursor)));

    // Resource limit enforcement on tiny budget.
    let tight = OpeningPreparationLimits {
        max_matches: 1,
        ..OpeningPreparationLimits::default()
    };
    let limited = db.read(&cancel, |s| s.prepare_opening(&query, &target, tight));
    assert!(matches!(limited, Err(Error::ResourceLimit)));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn public_si5_conformance_prepared_opening_and_e15_date_distributions() {
    let cancel = Cancel::default();
    let si5_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
    let db = Database::open(&si5_path, Options::default(), &cancel).expect("open SI5");
    let stale_db = Database::open(&si5_path, Options::default(), &cancel).expect("stale SI5");
    assert_eq!(db.family(), Family::Si5);

    let query = Query::new(Expr::True).with_sort(Sort::Id);
    let mut scratch = Scratch::default();
    let (target, mismatch_target) = db
        .read(&cancel, |s| {
            assert!(
                s.profiles()
                    .iter()
                    .any(|p| p.profile == Profile::PreparedOpeningExplorer)
            );
            let rec0 = s.read_record(GameId(0), &mut scratch)?;
            let rec1 = s.read_record(GameId(1), &mut scratch)?;
            let b0 = rec0.record.game.start.board()?;
            let mut b1 = rec1.record.game.start.board()?;
            if b1 == b0 {
                let mv = GigaMove::from_word(rec1.record.game.line.moves[0].word);
                let _ = b1.play_checkered(mv);
            }
            Ok((
                ExactPosition::from_board(&b0),
                ExactPosition::from_board(&b1),
            ))
        })
        .expect("first start positions");

    let (rows, stats) = db
        .read(&cancel, |s| {
            let rows = s.opening_rows(&query, &target, &PageRequest::new(128)?.with_total())?;
            let stats = s.opening_statistics(&query, &target)?;
            Ok((rows, stats))
        })
        .expect("SI5 golden opening");

    let golden = GoldenPreparedOpening {
        opening: GoldenOpening {
            query: &query,
            target: &target,
            rows: &rows.rows,
            continuations: &stats.continuations,
        },
        additional_sorts: &[Sort::WhiteEloDescending, Sort::DateDescending],
        mismatch_target: &mismatch_target,
        stale_database: Some(&stale_db),
    };
    check_prepared_opening(&db, &golden).expect("SI5 prepared opening conformance");

    // Verify E15 direct date counting against full query page enumeration across
    // constant, clustered, alternating, and diverse year distributions on a fresh SI4 corpus.
    let dir = temp_dir("e15-dates");
    let e4 = GigaMove::quiet(Square::from_coords(4, 1), Square::from_coords(4, 3));
    let e5 = GigaMove::quiet(Square::from_coords(4, 6), Square::from_coords(4, 4));
    let mut records = Vec::new();
    for i in 0u64..40 {
        let year = match i {
            0..10 => 2020, // constant
            10..20 => {
                if i < 15 {
                    2021
                } else {
                    2022
                }
            } // clustered
            20..30 => {
                if i % 2 == 0 {
                    2019
                } else {
                    2024
                }
            } // alternating
            _ => 2010 + (i as u16 % 15), // diverse
        };
        records.push(make_record(
            i,
            PartialDate {
                year,
                month: Some(1 + (i as u8 % 12)),
                day: Some(1 + (i as u8 % 28)),
            },
            Score::Draw,
            &[e4, e5],
        ));
    }
    si4_export::create(&dir, records.iter().map(Ok), &cancel).expect("export date corpus");
    let date_db = Database::open(&dir.join("database.si4"), Options::default(), &cancel).unwrap();
    let date_query = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(
        DateRange {
            from: Some(PartialDate {
                year: 2020,
                month: None,
                day: None,
            }),
            to: Some(PartialDate {
                year: 2023,
                month: None,
                day: None,
            }),
        },
    ))));
    date_db
        .read(&cancel, |s| {
            let count = s.query_count(&date_query)?;
            let page = s.page(
                &date_query,
                &PageRequest::new(100)?,
                Cancellation::default(),
            )?;
            assert_eq!(count, page.ids.len() as u64);
            assert!(count > 0 && count < 40);
            Ok(())
        })
        .expect("date count parity");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn exact_plies_si3_si4_checked_counts_and_opening() {
    use chessdb::metadata::NumberField;
    let cancel = Cancel::default();
    let dir = temp_dir("exact-plies-legacy");
    let e4 = GigaMove::quiet(Square::from_coords(4, 1), Square::from_coords(4, 3));
    let records = [
        make_record(0, PartialDate::default(), Score::Draw, &[]),
        make_record(1, PartialDate::default(), Score::Draw, &[e4]),
        make_record(
            2,
            PartialDate::default(),
            Score::Draw,
            &vec![GigaMove::NULL; 1024],
        ),
    ];
    si4_export::create_with_policy(
        &dir,
        records.iter().map(Ok),
        &cancel,
        si4_export::LossPolicy::default(),
    )
    .unwrap();
    // Transform only independent fixed-width SI4 header/row geometry into SI3.
    // All game bodies fit SI3's 16-bit record length; names share the family codec.
    let si4 = std::fs::read(dir.join("database.si4")).unwrap();
    let mut si3 = si4[..128].to_vec();
    si3[8..10].copy_from_slice(&300u16.to_be_bytes());
    for row in si4[182..].chunks_exact(47) {
        si3.extend_from_slice(&row[..6]);
        si3.extend_from_slice(&row[7..]);
    }
    std::fs::write(dir.join("database.si3"), si3).unwrap();
    for (from, to) in [("sg4", "sg3"), ("sn4", "sn3")] {
        std::fs::copy(
            dir.join(format!("database.{from}")),
            dir.join(format!("database.{to}")),
        )
        .unwrap();
    }
    let root = ExactPosition::from_board(&Board::startpos());
    for ext in ["si3", "si4"] {
        let db = Database::open(
            &dir.join(format!("database.{ext}")),
            Options::default(),
            &cancel,
        )
        .unwrap();
        db.read(&cancel, |s| {
            s.prepare_postings(1 << 20)?;
            s.prepare_reachability_with_workers(1 << 20, 2)?;
            for (min, max, expected) in [
                (0, Some(0), vec![GameId(0)]),
                (1, Some(1), vec![GameId(1)]),
                (1024, Some(1024), vec![GameId(2)]),
                (1, None, vec![GameId(1), GameId(2)]),
            ] {
                let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Number {
                    field: NumberField::MainlinePlies,
                    min: Some(min),
                    max,
                })));
                assert_eq!(s.query_count(&q)?, expected.len() as u64);
                assert_eq!(
                    s.page(
                        &q,
                        &PageRequest::new(10)?.with_total(),
                        Cancellation::default()
                    )?
                    .ids,
                    expected
                );
                assert_eq!(s.opening_count(&q, &root)?, expected.len() as u64);
                let rows = s.opening_rows(&q, &root, &PageRequest::new(10)?.with_total())?;
                assert_eq!(rows.page.ids, expected);
                assert_eq!(
                    s.opening_statistics(&q, &root)?.total,
                    expected.len() as u64
                );
                let prepared = s.prepare_opening(&q, &root, OpeningPreparationLimits::default())?;
                assert_eq!(s.prepared_opening_count(&prepared)?, expected.len() as u64);
            }
            Ok(())
        })
        .unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
}

/// The owning GigaChess 0.6.0 parser inferred Chess960 from the relocated
/// inactive white king despite only black retaining standard KQ castling.
/// Qualify actual legacy family decoding under published 0.6.1, including
/// exact start, legal move, typed count and opening query (no app workaround).
#[test]
fn standard_custom_fen_with_only_opponent_castling_rights_roundtrips_si3_si4() {
    use chessdb::metadata::NumberField;
    const EXACT_FEN: &str = "rnbqkb1r/ppppp1pp/3n1p2/8/1QP5/5P2/PP1PP1PP/RNBK1BNR b kq - 6 5";
    let board = gigachess::fen::parse_fen(EXACT_FEN).unwrap();
    assert!(!board.is_chess960());
    assert_eq!(board.to_fen(), EXACT_FEN);
    let mv = gigachess::san::san_to_move(&board, "e5").unwrap();
    let mut record = make_record(0, PartialDate::default(), Score::Draw, &[mv]);
    record.game.start = Start::Fen {
        fen: EXACT_FEN.into(),
        chess960: false,
    };
    record.attributes = RecordAttributes::authored(&record.game).unwrap();
    let cancel = Cancel::default();
    let dir = temp_dir("active-opponent-castling");
    si4_export::create_with_policy(
        &dir,
        [Ok(&record)],
        &cancel,
        si4_export::LossPolicy::default(),
    )
    .unwrap();

    let si4 = std::fs::read(dir.join("database.si4")).unwrap();
    let mut si3 = si4[..128].to_vec();
    si3[8..10].copy_from_slice(&300u16.to_be_bytes());
    for row in si4[182..].chunks_exact(47) {
        si3.extend_from_slice(&row[..6]);
        si3.extend_from_slice(&row[7..]);
    }
    std::fs::write(dir.join("database.si3"), si3).unwrap();
    for (from, to) in [("sg4", "sg3"), ("sn4", "sn3")] {
        std::fs::copy(
            dir.join(format!("database.{from}")),
            dir.join(format!("database.{to}")),
        )
        .unwrap();
    }
    let q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Number {
        field: NumberField::MainlinePlies,
        min: Some(1),
        max: Some(1),
    })));
    let target = ExactPosition::from_board(&board);
    for ext in ["si3", "si4"] {
        let db = Database::open(
            &dir.join(format!("database.{ext}")),
            Options::default(),
            &cancel,
        )
        .unwrap();
        db.read(&cancel, |s| {
            let mut scratch = Scratch::default();
            let decoded = s.read_record(GameId(0), &mut scratch)?.record.game;
            assert_eq!(decoded.start.board()?.to_fen(), EXACT_FEN);
            assert!(!decoded.start.board()?.is_chess960());
            assert_eq!(decoded.header.mainline_plies, 1);
            assert_eq!(decoded.line.moves[0].word, mv.word());
            assert_eq!(s.query_count(&q)?, 1);
            assert_eq!(s.opening_count(&q, &target)?, 1);
            Ok(())
        })
        .unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
}
