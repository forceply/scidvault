//! Interactive PreparedOpeningExplorer qualification benchmark for ScidVault 0.2.0.
use chessdb::{
    metadata::{TextField, TextMatch},
    query::{ExactPosition, Expr, MetadataAtom, PageRequest, Query, RecordAtom, Sort},
    read::{
        Database as _, OpeningCount, OpeningPreparationLimits, OpeningRows, OpeningStatistics,
        PreparedOpening as _, PreparedOpeningExplorer,
    },
    record::Cancel,
};
use gigachess::{Board, Move, Square};
use scidvault::{Database, Options};
use std::{path::PathBuf, time::Instant};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

fn measure_workload(
    db: &Database,
    label: &str,
    query: &Query,
    target: &ExactPosition,
    samples: usize,
) -> Result<String, Box<dyn std::error::Error>> {
    let cancel = Cancel::default();
    let q2 = query.clone().with_sort(Sort::BlackEloDescending);
    let q3 = query.clone().with_sort(Sort::DateDescending);

    let mut ord_single_ms = Vec::with_capacity(samples);
    let mut ord_seq_ms = Vec::with_capacity(samples);
    let mut prep_only_ms = Vec::with_capacity(samples);
    let mut prep_first_ms = Vec::with_capacity(samples);
    let mut prep_interactive_ms = Vec::with_capacity(samples);
    let mut prep_seq_ms = Vec::with_capacity(samples);
    let mut prep_retained_bytes = 0usize;
    let mut prep_rows = 0u64;

    for _ in 0..samples {
        let t0 = Instant::now();
        let (ord_count, ord_stats, ord_p1, ord_p2, ord_s2, ord_s3) = db.read(&cancel, |s| {
            let count = s.opening_count(query, target)?;
            let stats = s.opening_statistics(query, target)?;
            let p1 = s.opening_rows(query, target, &PageRequest::new(25)?.with_total())?;
            ord_single_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
            let p2 = if let Some(cur) = p1.page.next.clone() {
                s.opening_rows(query, target, &PageRequest::new(25)?.after(cur))?
            } else {
                p1.clone()
            };
            let s2 = s.opening_rows(&q2, target, &PageRequest::new(50)?)?;
            let s3 = s.opening_rows(&q3, target, &PageRequest::new(25)?)?;
            Ok((count, stats, p1, p2, s2, s3))
        })?;
        ord_seq_ms.push(t0.elapsed().as_secs_f64() * 1000.0);

        let tp0 = Instant::now();
        let prepared = db.read(&cancel, |s| {
            s.prepare_opening(query, target, OpeningPreparationLimits::default())
        })?;
        prep_only_ms.push(tp0.elapsed().as_secs_f64() * 1000.0);
        prep_retained_bytes = prepared.retained_bytes();

        let ti = Instant::now();
        let (p_count, p_stats, p_p1, p_p2, p_s2, p_s3) = db.read(&cancel, |s| {
            let count = s.prepared_opening_count(&prepared)?;
            let stats = s.prepared_opening_statistics(&prepared)?;
            let p1 = s.prepared_opening_rows(
                &prepared,
                query,
                target,
                &PageRequest::new(25)?.with_total(),
            )?;
            prep_first_ms.push(tp0.elapsed().as_secs_f64() * 1000.0);
            let p2 = if let Some(cur) = p1.page.next.clone() {
                s.prepared_opening_rows(
                    &prepared,
                    query,
                    target,
                    &PageRequest::new(25)?.after(cur),
                )?
            } else {
                p1.clone()
            };
            let s2 = s.prepared_opening_rows(&prepared, &q2, target, &PageRequest::new(50)?)?;
            let s3 = s.prepared_opening_rows(&prepared, &q3, target, &PageRequest::new(25)?)?;
            Ok((count, stats, p1, p2, s2, s3))
        })?;
        prep_interactive_ms.push(ti.elapsed().as_secs_f64() * 1000.0);
        prep_rows = p_count;
        drop(prepared);
        prep_seq_ms.push(tp0.elapsed().as_secs_f64() * 1000.0);

        assert_eq!(ord_count, p_count, "{label}: count mismatch");
        assert_eq!(ord_stats, p_stats, "{label}: stats mismatch");
        assert_eq!(ord_p1.rows, p_p1.rows, "{label}: p1 mismatch");
        assert_eq!(ord_p2.rows, p_p2.rows, "{label}: p2 mismatch");
        assert_eq!(ord_s2.rows, p_s2.rows, "{label}: s2 mismatch");
        assert_eq!(ord_s3.rows, p_s3.rows, "{label}: s3 mismatch");
    }

    let ord_med = median(ord_seq_ms);
    let prep_med = median(prep_seq_ms);
    let speedup = if prep_med > 0.0 {
        ord_med / prep_med
    } else {
        0.0
    };
    Ok(format!(
        "  \"{label}\": {{\"rows\": {prep_rows}, \"retained_bytes\": {prep_retained_bytes}, \"ordinary_first_ms\": {:.3}, \"ordinary_sequence_ms\": {:.3}, \"prepare_ms\": {:.3}, \"prepared_first_ms\": {:.3}, \"prepared_interactive_ms\": {:.3}, \"prepared_sequence_ms\": {:.3}, \"speedup\": {:.3}}}",
        median(ord_single_ms),
        ord_med,
        median(prep_only_ms),
        median(prep_first_ms),
        median(prep_interactive_ms),
        prep_med,
        speedup
    ))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("usage: <db.si5> [samples]")?,
    );
    let samples: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let cancel = Cancel::default();
    let db = Database::open(&path, Options::default(), &cancel)?;

    let root = Board::startpos();
    let mut after_e4 = root;
    let _ = after_e4.play_checkered(Move::quiet(
        Square::from_coords(4, 1),
        Square::from_coords(4, 3),
    ));
    let mut after_e4_c5 = after_e4;
    let _ = after_e4_c5.play_checkered(Move::quiet(
        Square::from_coords(2, 6),
        Square::from_coords(2, 4),
    ));

    let all = Query::new(Expr::True).with_sort(Sort::WhiteEloDescending);
    let sparse_player = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
        field: TextField::White,
        mode: TextMatch::Prefix,
        value: "a".into(),
    })))
    .with_sort(Sort::WhiteEloDescending);

    let entries = [
        measure_workload(
            &db,
            "dense_root",
            &all,
            &ExactPosition::from_board(&root),
            samples,
        )?,
        measure_workload(
            &db,
            "sicilian_e4_c5",
            &all,
            &ExactPosition::from_board(&after_e4_c5),
            samples,
        )?,
        measure_workload(
            &db,
            "sparse_player_root",
            &sparse_player,
            &ExactPosition::from_board(&root),
            samples,
        )?,
    ];
    println!("{{\n{}\n}}", entries.join(",\n"));
    Ok(())
}
