//! Baseline diagnostic only. Match the external C++ sink without PGN/SAN.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/logical_reader.rs"]
mod logical_reader;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;
use chessdb::{GameId, query::Snapshot, record::Cancel};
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
    let db = source5::Source::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    let cancel = Cancel::default();
    let mut expected = None;
    print!("{{\"workload\":\"start-board96-and-mainline-moves2\",\"samples\":[");
    for pair in 0..pairs {
        for j in 0..2 {
            let borrowed = (pair + j) % 2 == 1;
            let t = Instant::now();
            let result = db.read(None, |s| {
                let mut reader = s.sequential(1 << 20)?;
                let mut owned = logical_reader::Scratch::default();
                let mut native = source5::MainlineScratch::default();
                let mut digest = 0xcbf29ce484222325u64;
                let mut plies = 0u64;
                for i in 0..s.len() {
                    let r = reader.record_input(i)?;
                    let mut emit = |start: gigachess::Board,
                                    words: &mut dyn Iterator<Item = u16>|
                     -> Result<(), source::Error> {
                        let bytes = start.to_board96().map_err(|_| codec::Error::InvalidStart)?;
                        for b in (i as u64).to_le_bytes().into_iter().chain(bytes) {
                            digest = (digest ^ u64::from(b)).wrapping_mul(1099511628211);
                        }
                        let mut count = 0u64;
                        for word in words {
                            for b in word.to_le_bytes() {
                                digest = (digest ^ u64::from(b)).wrapping_mul(1099511628211);
                            }
                            count += 1;
                        }
                        for b in count.to_le_bytes() {
                            digest = (digest ^ u64::from(b)).wrapping_mul(1099511628211);
                        }
                        plies += count;
                        Ok(())
                    };
                    if borrowed {
                        let v = r.mainline(&mut native, None)?;
                        emit(v.start, &mut v.words.iter().copied())?;
                    } else {
                        let (v, _) = logical_reader::project5(
                            GameId(i as u64),
                            Snapshot {
                                source: [1; 16],
                                generation: 0,
                            },
                            r.row_view(),
                            r.names(),
                            r.encoding(),
                            r.body(),
                            &mut owned,
                            &cancel,
                        )
                        .map_err(|e| source::Error::Io(std::io::Error::other(e.to_string())))?;
                        let board =
                            v.game.start.board().map_err(|e| {
                                source::Error::Io(std::io::Error::other(e.to_string()))
                            })?;
                        emit(board, &mut v.game.line.moves.iter().map(|n| n.word))?;
                    }
                }
                Ok((s.len(), plies, digest))
            })?;
            let elapsed = t.elapsed().as_nanos();
            if let Some(prev) = expected {
                assert_eq!(result, prev);
            } else {
                expected = Some(result);
            }
            if pair != 0 || j != 0 {
                print!(",");
            }
            print!(
                "{{\"pair\":{pair},\"borrowed\":{borrowed},\"ns\":{elapsed},\"records\":{},\"plies\":{},\"digest\":\"{:016x}\"}}",
                result.0, result.1, result.2
            );
        }
    }
    println!("]}}");
    Ok(())
}
