//! Development-only native-to-native streaming copy. Source provenance
//! loss is explicitly approved; reported counts and semantic facts are not.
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
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    GameId,
    query::Snapshot,
    record::{Cancel, Error},
};
use std::{path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let input = PathBuf::from(args.next().ok_or("source index")?);
    let dest = PathBuf::from(args.next().ok_or("new destination directory")?);
    let encoding = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        None | Some("utf8") => codec::TextEncoding::Utf8,
        Some("latin1") => codec::TextEncoding::Latin1,
        _ => return Err("encoding".into()),
    };
    let t = Instant::now();
    let db = source::Source::open_encoded(
        &input,
        source::Limits {
            index_bytes: 512 << 20,
            name_bytes: 512 << 20,
        },
        encoding,
    )?;
    let open = t.elapsed().as_nanos();
    let cancel = Cancel::default();
    let t = Instant::now();
    let report = db.read(|s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = logical_reader::Scratch::default();
        // Development-only source-local identity; no persistent or exported
        // snapshot authority. Source::read checks the companions on exit.
        let snapshot = Snapshot {
            source: [0; 16],
            generation: 0,
        };
        let rows = (0..s.len()).filter_map(|i| {
            let Some(h) = s.header(i) else {
                return Some(Err(Error::NotFound));
            };
            if h.flags() & 8 != 0 {
                return None;
            }
            Some((|| {
                let bytes = reader
                    .record_bytes(i)
                    .map_err(|e| Error::Corrupt(e.to_string()))?;
                logical_reader::project(
                    GameId(i as u64),
                    snapshot,
                    h,
                    s.names(),
                    bytes,
                    &mut scratch,
                    &cancel,
                )
                .map(|(r, _)| r)
            })())
        });
        Ok(codec::logical_writer::create4_with_policy(
            &dest,
            rows,
            &cancel,
            codec::logical_writer::LossPolicy {
                source_evidence: true,
                reported_count: false,
            },
        ))
    })??;
    let elapsed = t.elapsed().as_nanos();
    let mut bytes = 0;
    for ext in ["si4", "sn4", "sg4"] {
        bytes += std::fs::metadata(dest.join(format!("database.{ext}")))?.len();
    }
    println!(
        "{{\"records\":{},\"open_ns\":{open},\"copy_ns\":{elapsed},\"bytes\":{bytes},\"source_evidence_records\":{},\"reported_count_records\":{}}}",
        report.records, report.source_evidence_records, report.reported_count_records
    );
    Ok(())
}
