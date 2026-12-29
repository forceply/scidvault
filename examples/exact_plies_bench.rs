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
    let expected_opening = db.read(&c, |s| {
        let mut n = 0;
        let mut req = PageRequest::new(1000)?;
        loop {
            let p = s.opening_rows(&all, &root, &req)?;
            n += p.rows.iter().filter(|r| positive.contains(&r.id)).count() as u64;
            if let Some(next) = p.page.next {
                req = PageRequest::new(1000)?.after(next)
            } else {
                break;
            }
        }
        Ok(n)
    })?;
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
