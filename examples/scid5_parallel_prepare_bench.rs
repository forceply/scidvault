//! Bounded parallel exact-count replay diagnostics on a real scoped source.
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
#[path = "../src/driver5.rs"]
mod driver5;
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
#[path = "../src/source5.rs"]
mod source5;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{read::Database as DatabaseContract, record::Cancel};
use std::{path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let pairs: usize = args
        .next()
        .ok_or("pairs")?
        .to_str()
        .ok_or("pairs")?
        .parse()?;
    assert!(pairs > 0);
    let cancel = Cancel::default();
    let workers = [1, 2, 4, 8];
    print!(
        "{{\"available_parallelism\":{},\"workloads\":[",
        std::thread::available_parallelism()?.get()
    );
    for (kind, material) in [false, true].into_iter().enumerate() {
        if kind != 0 {
            print!(",");
        }
        let label = if material { "material" } else { "reachability" };
        print!("{{\"workload\":\"{label}\",\"samples\":[");
        let mut expected = None;
        for pair in 0..pairs {
            for j in 0..workers.len() {
                let w = workers[(pair + j) % workers.len()];
                let db = driver5::Database5::open(
                    &path,
                    source5::Limits::default(),
                    codec::TextEncoding::Utf8,
                    &cancel,
                )?;
                let t = Instant::now();
                let info = db.read(&cancel, |s| {
                    if material {
                        s.prepare_material_with_workers(1 << 20, w)?;
                        Ok(s.material_info().unwrap())
                    } else {
                        s.prepare_reachability_with_workers(1 << 20, w)?;
                        Ok(s.reachability_info().unwrap())
                    }
                })?;
                let ns = t.elapsed().as_nanos();
                if let Some(prev) = expected {
                    assert_eq!(info, prev);
                } else {
                    expected = Some(info);
                }
                if pair != 0 || j != 0 {
                    print!(",");
                }
                print!(
                    "{{\"pair\":{pair},\"workers\":{w},\"ns\":{ns},\"certified\":{},\"bytes\":{}}}",
                    info.0, info.1
                );
            }
        }
        print!("]}}");
    }
    println!("]}}");
    Ok(())
}
