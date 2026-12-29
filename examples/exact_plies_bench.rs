//! Paired release diagnostic: shared public geometry fixture, no restricted or proprietary data.
use chessdb::{
    GameId,
    metadata::{Field, NumberField},
    query::{
        Cancellation, ExactPosition, Expr, MetadataAtom, PageRequest, Query, QueryPages, RecordAtom,
    },
    read::{Database as _, OpeningCount, OpeningRows, RecordRead, SearchCount},
    record::Cancel,
};
use scidvault::{Database, Options, Scratch};
use std::{collections::HashSet, hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let mode = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "common".to_owned());
    let reps: usize = std::env::args()
        .nth(3)
        .unwrap_or_else(|| "9".to_owned())
        .parse()?;
    let c = Cancel::default();
    let db = Database::open(&path, Options::default(), &c)?;
    let all = Query::new(Expr::True);
    let header = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Present(
        Field::Text(chessdb::metadata::TextField::White),
    ))));
    let exact = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Number {
        field: NumberField::MainlinePlies,
        min: Some(1),
        max: None,
    })));
    let root = ExactPosition::from_board(&gigachess::Board::startpos());
    let eligible = db.read(&c, |s| {
        let mut all_ids = Vec::new();
        let mut req = PageRequest::new(1000)?;
        loop {
            let p = s.page(&all, &req, Cancellation::default())?;
            all_ids.extend(p.ids);
            if let Some(next) = p.next {
                req = PageRequest::new(1000)?.after(next)
            } else {
                break;
            }
        }
        Ok(all_ids)
    })?;
    let owned = || {
        db.read(&c, |s| {
            let mut ids = HashSet::<GameId>::new();
            let mut scratch = Scratch::default();
            for id in &eligible {
                if s.read_record(*id, &mut scratch)?
                    .record
                    .game
                    .header
                    .mainline_plies
                    > 0
                {
                    ids.insert(*id);
                }
            }
            Ok(ids)
        })
    };
    let positive = owned()?;
    let oracle_opening_rows = db.read(&c, |s| {
        let mut rows = Vec::new();
        let mut req = PageRequest::new(1000)?;
        loop {
            let p = s.opening_rows(&all, &root, &req)?;
            rows.extend(p.rows.into_iter().filter(|r| positive.contains(&r.id)));
            if let Some(next) = p.page.next {
                req = PageRequest::new(1000)?.after(next)
            } else {
                break;
            }
        }
        Ok(rows)
    })?;
    let expected_opening = oracle_opening_rows.len() as u64;
    let expected_header = db.read(&c, |s| s.query_count(&header))?;
    let expected_all_opening = db.read(&c, |s| s.opening_count(&all, &root))?;
    if mode == "exact" {
        assert_eq!(
            db.read(&c, |s| s.query_count(&exact))?,
            positive.len() as u64
        );
        assert_eq!(
            db.read(&c, |s| s.opening_count(&exact, &root))?,
            expected_opening
        );
        // Independent owned-record membership and ordinary opening-row
        // filtering are exact ordered row oracles, outside timed samples.
        let expected_ids: Vec<_> = eligible
            .iter()
            .filter(|id| positive.contains(id))
            .copied()
            .collect();
        db.read(&c, |s| {
            let mut offset = 0;
            let mut req = PageRequest::new(1000)?;
            loop {
                let page = s.page(&exact, &req, Cancellation::default())?;
                assert_eq!(page.ids, expected_ids[offset..offset + page.ids.len()]);
                offset += page.ids.len();
                if let Some(next) = page.next {
                    req = PageRequest::new(1000)?.after(next);
                } else {
                    break;
                }
            }
            assert_eq!(offset, expected_ids.len());
            offset = 0;
            let mut req = PageRequest::new(1000)?;
            loop {
                let page = s.opening_rows(&exact, &root, &req)?;
                assert_eq!(
                    page.rows,
                    oracle_opening_rows[offset..offset + page.rows.len()]
                );
                offset += page.rows.len();
                if let Some(next) = page.page.next {
                    req = PageRequest::new(1000)?.after(next);
                } else {
                    break;
                }
            }
            assert_eq!(offset, oracle_opening_rows.len());
            Ok(())
        })?;
        // Stable diagnostic digest of already compared rows (outside timing).
        let mut digest = 0xcbf29ce484222325u64;
        for id in &expected_ids {
            for byte in id.0.to_le_bytes() {
                digest = (digest ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        for row in &oracle_opening_rows {
            for byte in row
                .id
                .0
                .to_le_bytes()
                .into_iter()
                .chain(row.ply.to_le_bytes())
                .chain(row.next.unwrap_or(0).to_le_bytes())
                .chain([u8::from(row.next.is_some())])
            {
                digest = (digest ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        }
        eprintln!(
            "exact ordered rows parity digest: {digest:016x}, ids={}, opening={}",
            expected_ids.len(),
            oracle_opening_rows.len()
        );
    }
    // One untimed warmup precedes CSV samples. Use identical data and release profile in both arms.
    for i in 0..=reps {
        for (name, query, target, expected) in [
            ("header", &header, false, expected_header),
            ("opening", &all, true, expected_all_opening),
        ] {
            let t = Instant::now();
            let got = db.read(&c, |s| {
                if target {
                    s.opening_count(query, &root)
                } else {
                    s.query_count(query)
                }
            })?;
            assert_eq!(got, expected);
            black_box(got);
            if i > 0 {
                println!("{name},{i},{},{got}", t.elapsed().as_nanos());
            }
        }
        if mode == "exact" {
            for (name, target, expected) in [
                ("exact_count", false, positive.len() as u64),
                ("exact_opening", true, expected_opening),
            ] {
                let t = Instant::now();
                let got = db.read(&c, |s| {
                    if target {
                        s.opening_count(&exact, &root)
                    } else {
                        s.query_count(&exact)
                    }
                })?;
                assert_eq!(got, expected);
                black_box(got);
                if i > 0 {
                    println!("{name},{i},{},{got}", t.elapsed().as_nanos());
                }
            }
            let t = Instant::now();
            let ids = owned()?;
            assert_eq!(ids, positive);
            black_box(&ids);
            if i > 0 {
                println!("owned_count,{i},{},{}", t.elapsed().as_nanos(), ids.len());
            }
        }
    }
    eprintln!(
        "eligible={} nonempty={} opening_nonempty={}",
        eligible.len(),
        positive.len(),
        expected_opening
    );
    Ok(())
}
