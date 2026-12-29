//! Independently authored Room 2 SI5 fixture through the exported driver.
//! No comparator-derived expectations or private driver modules.
use chessdb::{
    GameId, MoveNumbering,
    material::{Count, MaterialCondition, SideMaterial},
    query::{
        BoardAtom, Cancellation, ExactPosition, Expr, PageRequest, PositionSearch, Projection,
        Query, QueryPages, QueryWitnesses, RecordAtom, VariationScope, Window,
    },
    read::{
        Database as _, OpeningCount, OpeningPreparationLimits, OpeningRows, OpeningStatistics,
        PreparedOpeningExplorer, SearchCount,
    },
    record::{Cancel, Error},
};
use scidvault::{Database, Options};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Fixture {
    fn new(label: &str, bodies: &[(&[u8], u16)]) -> Self {
        let p = std::env::temp_dir().join(format!(
            "scidvault-public-golden-{label}-{}",
            std::process::id()
        ));
        fs::create_dir(&p).unwrap();
        let mut index = Vec::new();
        let mut data = Vec::new();
        // Same independently authored synthetic SI5 row shape as the admitted
        // phase2_authored_fixture: default fields, reported plies and byte range.
        for (body, plies) in bodies {
            let mut words = [0u32; 14];
            words[7] = u32::from(*plies) << 22;
            words[8] = (body.len() as u32) << 15;
            words[9] = data.len() as u32;
            for w in words {
                index.extend(w.to_le_bytes());
            }
            data.extend_from_slice(body);
        }
        fs::write(p.join("records.si5"), index).unwrap();
        fs::write(p.join("records.sg5"), data).unwrap();
        fs::write(p.join("records.sn5"), b"\x08P\x09E\x0aS\x0bR").unwrap();
        Self(p)
    }
    fn open(&self, cancel: &Cancel) -> Database {
        Database::open(&self.0.join("records.si5"), Options::default(), cancel).unwrap()
    }
}
fn position(fen: &str) -> ExactPosition {
    ExactPosition::from_board(&gigachess::fen::parse_fen(fen).unwrap())
}
fn exists(atom: BoardAtom, scope: VariationScope) -> Expr<RecordAtom> {
    Expr::atom(RecordAtom::Exists(
        PositionSearch::new(
            Expr::atom(atom),
            Window::new(1, u16::MAX, 1, MoveNumbering::Relative, scope).unwrap(),
        )
        .unwrap(),
    ))
}
fn queen() -> BoardAtom {
    BoardAtom::Material(MaterialCondition {
        white: SideMaterial {
            queens: Some(Count::exactly(1)),
            ..Default::default()
        },
        ..Default::default()
    })
}
#[test]
fn public_golden_ids_witnesses_and_preparation() {
    let f = Fixture::new(
        "valid",
        &[
            (&[0, 0, 15], 0),
            (&[0, 0, 0xcf, 0xcf, 15], 2),
            (&[0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15], 2),
        ],
    );
    let cancel = Cancel::default();
    let e4 = position("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
    let d4 = position("rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1");
    let main = VariationScope::Mainline;
    let all = VariationScope::AllVariations;
    let qe = exists(BoardAtom::Exact(e4.clone()), main);
    let qd = exists(BoardAtom::Exact(d4.clone()), all);
    let qm = exists(queen(), main);
    let cases = [
        (Query::new(qe.clone()), vec![GameId(1), GameId(2)]),
        (Query::new(qd.clone()), vec![GameId(2)]),
        (Query::new(exists(BoardAtom::Exact(d4), main)), vec![]),
        (
            Query::new(qm.clone()),
            vec![GameId(0), GameId(1), GameId(2)],
        ),
        (Query::new(qe.and(qm)), vec![GameId(1), GameId(2)]),
    ];
    for workers in [0, 1, 4] {
        let db = f.open(&cancel);
        db.read(&cancel, |s| {
            if workers > 0 {
                s.prepare_reachability_with_workers(1 << 20, workers)?;
            }
            for (q, expected) in &cases {
                assert_eq!(s.query_count(q)?, expected.len() as u64);
                let mut ids = Vec::new();
                let mut req = PageRequest::new(1)?.with_total();
                loop {
                    let page = s.page(q, &req, Cancellation::default())?;
                    assert_eq!(page.exact_total, Some(expected.len() as u64));
                    ids.extend(page.ids);
                    if let Some(next) = page.next {
                        req = PageRequest::new(1)?.with_total().after(next);
                    } else {
                        break;
                    }
                }
                assert_eq!(&ids, expected);
            }
            let wq = Query::new(qd.clone()).with_projection(Projection::AllWitnesses);
            assert!(
                s.record_witnesses(GameId(1), &wq, Cancellation::default())?
                    .is_none()
            );
            let w = s
                .record_witnesses(GameId(2), &wq, Cancellation::default())?
                .unwrap();
            assert_eq!(w.len(), 1);
            assert_eq!(w[0].game, GameId(2));
            assert_eq!(w[0].ply, 1);
            assert!(!w[0].variation.is_empty());
            assert_eq!(w[0].next, None);
            let q = Query::new(Expr::True);
            let rows = s.opening_rows(&q, &e4, &PageRequest::new(3)?.with_total())?;
            let stats = s.opening_statistics(&q, &e4)?;
            assert_eq!(rows.page.ids, [GameId(1), GameId(2)]);
            assert_eq!(stats.total, 2);
            assert_eq!(s.opening_count(&q, &e4)?, 2);
            let prepared = s.prepare_opening(&q, &e4, OpeningPreparationLimits::default())?;
            assert_eq!(s.prepared_opening_count(&prepared)?, 2);
            assert_eq!(s.prepared_opening_statistics(&prepared)?, stats);
            let pr =
                s.prepared_opening_rows(&prepared, &q, &e4, &PageRequest::new(3)?.with_total())?;
            assert_eq!(pr.rows, rows.rows);
            Ok(())
        })
        .unwrap();
    }
}
#[test]
fn public_golden_reached_corruption_and_cancellation() {
    let f = Fixture::new("corrupt", &[(&[0, 0, 0xcf], 1)]);
    let c = Cancel::default();
    let db = f.open(&c);
    let e4 = position("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
    let root = ExactPosition::from_board(&gigachess::Board::startpos());
    let q = Query::new(exists(queen(), VariationScope::Mainline));
    db.read(&c, |s| {
        // Material already matches at root, but the malformed suffix must fail.
        assert!(s.query_count(&q).is_err());
        assert!(
            s.page(&q, &PageRequest::new(1)?, Cancellation::default())
                .is_err()
        );
        assert!(s.opening_count(&Query::new(Expr::True), &root).is_err());
        assert!(s.opening_count(&Query::new(Expr::True), &e4).is_err());
        assert!(
            s.prepare_opening(
                &Query::new(Expr::True),
                &root,
                OpeningPreparationLimits::default()
            )
            .is_err()
        );
        let stop = || true;
        assert_eq!(
            s.page(&q, &PageRequest::new(1)?, Cancellation(Some(&stop)))
                .unwrap_err(),
            Error::Cancelled
        );
        Ok(())
    })
    .unwrap();
    let valid = Fixture::new("cancel", &[(&[0, 0, 0xcf, 0xcf, 15], 2)]);
    let db = valid.open(&c);
    db.read(&c, |s| {
        let polls = AtomicUsize::new(0);
        let stop = || polls.fetch_add(1, Ordering::Relaxed) >= 3;
        assert_eq!(
            s.page(&q, &PageRequest::new(1)?, Cancellation(Some(&stop)))
                .unwrap_err(),
            Error::Cancelled
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn public_golden_authored_annotations_variations_and_geometry_chess960() {
    use chessdb::{
        annotation::{Criterion, Predicate, Scope},
        metadata::{DateRange, PartialDate, PlayerSide, RatingKind, TextField},
        query::MetadataAtom,
        read::RecordRead,
        text::TextMatch,
    };
    use scidvault::Scratch;
    use std::path::Path;

    let authored = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("qualification/scid5/48163630429/5.0.2-authored/authored.si5");
    if authored.exists() {
        let cancel = Cancel::default();
        let db = Database::open(&authored, Options::default(), &cancel).unwrap();
        db.read(&cancel, |s| {
            let mut scratch = Scratch::default();
            let rec0 = s.read_record(GameId(0), &mut scratch)?.record;
            assert_eq!(rec0.game.header.white.name.as_deref(), Some("Alpha"));
            assert_eq!(rec0.game.line.initial_comments, vec!["root annotation"]);
            assert_eq!(rec0.game.line.moves.len(), 4);
            assert_eq!(rec0.game.line.moves[0].alternatives.len(), 2);

            let ann_q = Query::new(Expr::atom(RecordAtom::Annotation(Predicate::new(
                Scope::Any,
                Criterion::Text {
                    value: "nested Nf6".into(),
                    mode: TextMatch::Contains,
                },
            ))));
            let p = s.page(
                &ann_q,
                &PageRequest::new(10)?.with_total(),
                Cancellation::default(),
            )?;
            assert_eq!(p.ids, vec![GameId(0)]);
            assert_eq!(p.exact_total, Some(1));
            assert_eq!(s.query_count(&ann_q)?, 1);

            let date_q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(
                DateRange {
                    from: Some(PartialDate {
                        year: 2024,
                        month: Some(2),
                        day: Some(29),
                    }),
                    to: Some(PartialDate {
                        year: 2024,
                        month: Some(2),
                        day: Some(29),
                    }),
                },
            ))));
            let dp = s.page(
                &date_q,
                &PageRequest::new(10)?.with_total(),
                Cancellation::default(),
            )?;
            assert_eq!(dp.ids, vec![GameId(0)]);
            assert_eq!(s.query_count(&date_q)?, 1);

            let white_elo_q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
                side: PlayerSide::White,
                kind: RatingKind::ELO,
                min: Some(2400),
                max: Some(2400),
            })));
            // SCID 5.0.2 oracle encodes WhiteRating (Generic 2400) and BlackElo (ELO 2300).
            assert_eq!(s.query_count(&white_elo_q)?, 0);

            let elo_q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Rating {
                side: PlayerSide::Black,
                kind: RatingKind::ELO,
                min: Some(2300),
                max: Some(2300),
            })));
            assert_eq!(s.query_count(&elo_q)?, 1);
            let ep = s.page(
                &elo_q,
                &PageRequest::new(10)?.with_total(),
                Cancellation::default(),
            )?;
            assert_eq!(ep.ids, vec![GameId(0)]);

            let text_q = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
                field: TextField::Event,
                value: "Castling".into(),
                mode: TextMatch::Exact,
            })));
            assert_eq!(s.query_count(&text_q)?, 1);
            let tp = s.page(
                &text_q,
                &PageRequest::new(10)?.with_total(),
                Cancellation::default(),
            )?;
            assert_eq!(tp.ids, vec![GameId(1)]);

            let d5_var = position("rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq d6 0 2");
            let qv = Query::new(exists(
                BoardAtom::Exact(d5_var),
                VariationScope::AllVariations,
            ))
            .with_projection(Projection::AllWitnesses);
            let w = s
                .record_witnesses(GameId(0), &qv, Cancellation::default())?
                .unwrap();
            assert_eq!(w.len(), 1);
            assert_eq!(w[0].variation, vec![0, 0]);
            assert_eq!(w[0].ply, 2);
            Ok(())
        })
        .unwrap();
    }

    let geometry = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
    let cancel = Cancel::default();
    let db = Database::open(&geometry, Options::default(), &cancel).unwrap();
    db.read(&cancel, |s| {
        let rook = BoardAtom::Material(MaterialCondition {
            white: SideMaterial {
                rooks: Some(Count { min: 1, max: 10 }),
                ..Default::default()
            },
            ..Default::default()
        });
        let q = Query::new(exists(rook, VariationScope::Mainline));
        let total = s.query_count(&q)?;
        let mut ids = Vec::new();
        let mut req = PageRequest::new(17)?.with_total();
        loop {
            let page = s.page(&q, &req, Cancellation::default())?;
            assert_eq!(page.exact_total, Some(total));
            ids.extend(page.ids);
            if let Some(next) = page.next {
                req = PageRequest::new(17)?.with_total().after(next);
            } else {
                break;
            }
        }
        assert_eq!(ids.len() as u64, total);
        assert_eq!(total, 56);
        let black_rook = BoardAtom::Material(MaterialCondition {
            black: SideMaterial {
                rooks: Some(Count { min: 1, max: 10 }),
                ..Default::default()
            },
            ..Default::default()
        });
        assert_eq!(
            s.query_count(&Query::new(exists(black_rook, VariationScope::Mainline)))?,
            56
        );
        Ok(())
    })
    .unwrap();
}

fn plies(min: Option<u32>, max: Option<u32>) -> Expr<RecordAtom> {
    Expr::atom(RecordAtom::Metadata(chessdb::query::MetadataAtom::Number {
        field: chessdb::metadata::NumberField::MainlinePlies,
        min,
        max,
    }))
}

#[test]
fn exact_plies_si5_pages_opening_prepared_and_modulo_distinction() {
    use chessdb::metadata::CountUnit;
    use chessdb::read::RecordRead;
    let mut long = vec![0; 1026]; // tags+flags, then 1024 null moves
    long.push(15);
    let f = Fixture::new(
        "exact-plies",
        &[
            (&[0, 0, 15], 0),
            (&[0, 0, 0xcf, 15], 999), // intentionally wrong reported count
            (&[0, 0, 0xcf, 13, 0xbf, 14, 0xcf, 15], 2),
            (&long, 0),
        ],
    );
    let cancel = Cancel::default();
    let db = f.open(&cancel);
    let root = ExactPosition::from_board(&gigachess::Board::startpos());
    let nonempty = Query::new(plies(Some(1), None));
    let prepared = db
        .read(&cancel, |s| {
            for (q, expected) in [
                (Query::new(plies(Some(0), Some(0))), vec![GameId(0)]),
                (Query::new(plies(Some(1), Some(1))), vec![GameId(1)]),
                (Query::new(plies(Some(2), Some(2))), vec![GameId(2)]),
                (Query::new(plies(Some(1024), Some(1024))), vec![GameId(3)]),
                (nonempty.clone(), vec![GameId(1), GameId(2), GameId(3)]),
                (Query::new(plies(Some(1), None).negate()), vec![GameId(0)]),
            ] {
                assert_eq!(s.query_count(&q)?, expected.len() as u64);
                let mut req = PageRequest::new(1)?.with_total();
                let mut ids = Vec::new();
                loop {
                    let page = s.page(&q, &req, Cancellation::default())?;
                    assert_eq!(page.exact_total, Some(expected.len() as u64));
                    ids.extend(page.ids);
                    if let Some(next) = page.next {
                        req = PageRequest::new(1)?.with_total().after(next);
                    } else {
                        break;
                    }
                }
                assert_eq!(ids, expected);
                assert_eq!(s.opening_count(&q, &root)?, expected.len() as u64);
                let rows = s.opening_rows(&q, &root, &PageRequest::new(10)?.with_total())?;
                assert_eq!(rows.page.ids, expected);
                assert_eq!(
                    s.opening_statistics(&q, &root)?.total,
                    expected.len() as u64
                );
            }
            let reported = Query::new(Expr::atom(RecordAtom::Metadata(
                chessdb::query::MetadataAtom::ReportedCount {
                    unit: CountUnit::Plies,
                    min: Some(0),
                    max: Some(0),
                },
            )));
            // A modulo-zero report cannot prove exact zero (could be 1024).
            assert!(
                s.page(&reported, &PageRequest::new(10)?, Cancellation::default())?
                    .ids
                    .is_empty()
            );
            let mut scratch = scidvault::Scratch::default();
            for (id, count) in [0, 1, 2, 1024].into_iter().enumerate() {
                assert_eq!(
                    s.read_record(GameId(id as u64), &mut scratch)?
                        .record
                        .game
                        .header
                        .mainline_plies,
                    count
                );
            }
            let mixed =
                Query::new(plies(Some(2), Some(2)).and(exists(queen(), VariationScope::Mainline)));
            assert_eq!(s.query_count(&mixed)?, 1);
            let rows = s.opening_rows(&nonempty, &root, &PageRequest::new(10)?.with_total())?;
            assert_eq!(rows.rows[0].ply, 0);
            assert!(rows.rows[0].next.is_some());
            let prepared =
                s.prepare_opening(&nonempty, &root, OpeningPreparationLimits::default())?;
            assert_eq!(s.prepared_opening_count(&prepared)?, 3);
            assert_eq!(
                s.prepared_opening_rows(
                    &prepared,
                    &nonempty,
                    &root,
                    &PageRequest::new(10)?.with_total()
                )?
                .rows,
                rows.rows
            );
            Ok(prepared)
        })
        .unwrap();
    let second = f.open(&cancel);
    assert_eq!(
        second
            .read(&cancel, |s| s.prepared_opening_count(&prepared))
            .unwrap_err(),
        Error::StaleCursor
    );
    // External companion mutation cannot silently reuse a stale handle.
    let data = f.0.join("records.sg5");
    let mut bytes = fs::read(&data).unwrap();
    bytes.push(0);
    fs::write(&data, bytes).unwrap();
    assert_eq!(
        db.read(&cancel, |s| s.query_count(&nonempty)).unwrap_err(),
        Error::Conflict
    );
}

#[test]
fn exact_plies_lazy_corruption_and_cancellation() {
    use chessdb::annotation::{Criterion, Predicate, Scope};
    let f = Fixture::new("exact-plies-corrupt", &[(&[0, 0, 0xcf], 1)]);
    let cancel = Cancel::default();
    let db = f.open(&cancel);
    let nonempty = plies(Some(1), None);
    let root = ExactPosition::from_board(&gigachess::Board::startpos());
    db.read(&cancel, |s| {
        for (expr, expected) in [
            (Expr::True.or(nonempty.clone()), 1),
            (Expr::False.and(nonempty.clone()), 0),
        ] {
            let q = Query::new(expr);
            assert_eq!(s.query_count(&q)?, expected);
        }
        let q = Query::new(nonempty.clone());
        assert!(s.query_count(&q).is_err());
        assert!(s.opening_count(&q, &root).is_err());
        // A false earlier metadata branch skips even a corrupt body in opening selection.
        assert_eq!(
            s.opening_count(&Query::new(Expr::False.and(nonempty.clone())), &root)?,
            0
        );
        let ann = Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Symbol(1),
        )));
        assert_eq!(
            s.query_count(&Query::new(Expr::True.or(nonempty.clone().and(ann))))?,
            1
        );
        Ok(())
    })
    .unwrap();
    let mut long = vec![0; 4098];
    long.push(15);
    let f = Fixture::new("exact-plies-cancel", &[(&long, 0)]);
    let db = f.open(&cancel);
    db.read(&cancel, |s| {
        let polls = AtomicUsize::new(0);
        let stop = || polls.fetch_add(1, Ordering::Relaxed) >= 12;
        assert_eq!(
            s.page(
                &Query::new(nonempty),
                &PageRequest::new(1)?,
                Cancellation(Some(&stop))
            )
            .unwrap_err(),
            Error::Cancelled
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn exact_plies_geometry_variant_oracle() {
    use chessdb::read::RecordRead;
    use std::collections::BTreeMap;
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
    let cancel = Cancel::default();
    let db = Database::open(&fixture, Options::default(), &cancel).unwrap();
    db.read(&cancel, |s| {
        let ids = s
            .page(
                &Query::new(Expr::True),
                &PageRequest::new(200)?,
                Cancellation::default(),
            )?
            .ids;
        assert_eq!(ids.len(), 112);
        let mut counts = BTreeMap::<u32, Vec<GameId>>::new();
        let mut scratch = scidvault::Scratch::default();
        for id in ids {
            let record = s.read_record(id, &mut scratch)?.record;
            let n = record.game.header.mainline_plies;
            assert_eq!(n as usize, record.game.line.moves.len());
            counts.entry(n).or_default().push(id);
        }
        for (n, ids) in counts {
            let q = Query::new(plies(Some(n), Some(n)));
            assert_eq!(
                s.page(&q, &PageRequest::new(200)?, Cancellation::default())?
                    .ids,
                ids
            );
        }
        Ok(())
    })
    .unwrap();
}
