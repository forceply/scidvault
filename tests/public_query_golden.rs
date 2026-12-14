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
