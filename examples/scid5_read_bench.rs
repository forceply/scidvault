//! Native SI5 read foundation diagnostic, not a public-driver benchmark.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;

use codec::{AnnotatedEvent, Event};
use std::{hint::black_box, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("SI5 index")?);
    let start = Instant::now();
    let mut db = source5::Source::open(
        &path,
        if std::env::var_os("SCID5_LARGE_CORPUS").as_deref() == Some(std::ffi::OsStr::new("1")) {
            source5::Limits::capacity()
        } else {
            source5::Limits::default()
        },
        codec::TextEncoding::Utf8,
        None,
    )?;
    let open_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    let games = db.read(None, |session| {
        for id in 0..session.len() {
            let row = session.row(id).ok_or(codec::Error::InvalidIndex)?;
            black_box(row.decode());
            for (kind, native_id) in [0, 0, 1, 2, 3].into_iter().zip(row.ids()) {
                black_box(
                    session
                        .names()
                        .get(kind, native_id)
                        .ok_or(codec::Error::InvalidName)?,
                );
            }
        }
        Ok(session.len())
    })?;
    let header_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    let (mut mainline, mut moves, mut comments, mut nags, mut tags, mut chess960) =
        (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    db.read(None, |session| {
        let mut records = source5::Scratch::default();
        let mut annotations = codec::AnnotationScratch::default();
        for id in 0..session.len() {
            let record = session.record(id, &mut records, None)?;
            record.scan(&mut annotations, None, |event| {
                match &event {
                    AnnotatedEvent::Physical { event, .. } => match event {
                        Event::Start { board, .. } => chess960 += u64::from(board.is_chess960()),
                        Event::Move { depth, .. } => {
                            moves += 1;
                            mainline += u64::from(*depth == 0);
                        }
                        Event::Tag { .. } => tags += 1,
                        Event::Nag(_) => nags += 1,
                        _ => {}
                    },
                    AnnotatedEvent::Comment { .. } => comments += 1,
                }
                black_box(event);
            })?;
        }
        Ok(())
    })?;
    let scan_ns = start.elapsed().as_nanos();
    println!(
        "{{\"records\":{games},\"mainline\":{mainline},\"moves\":{moves},\"raw_comments\":{comments},\"nags\":{nags},\"raw_tags\":{tags},\"chess960\":{chess960},\"open_ns\":{open_ns},\"header_ns\":{header_ns},\"scan_ns\":{scan_ns}}}"
    );
    Ok(())
}
