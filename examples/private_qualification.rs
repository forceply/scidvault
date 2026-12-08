//! Local-only bounded read-only qualification. Emits aggregate counters,
//! never names, comments, moves, paths or per-game fingerprints.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;
use codec::{AnnotatedEvent, AnnotationScratch, Event, TextEncoding};
use source::{Limits, Source};
use std::{path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let encoding = match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("utf8") => TextEncoding::Utf8,
        Some("latin1") => TextEncoding::Latin1,
        Some("windows1252") => TextEncoding::Windows1252,
        _ => return Err("explicit encoding required".into()),
    };
    let max_mib: usize = args
        .next()
        .and_then(|s| s.to_str().and_then(|s| s.parse().ok()))
        .ok_or("memory limit MiB required")?;
    let max = max_mib
        .checked_mul(1 << 20)
        .ok_or("memory limit overflow")?;
    if args.next().is_some() {
        return Err("unexpected arguments".into());
    }
    if path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("si5"))
    {
        return qualify5(&path, max, encoding);
    }
    let t = Instant::now();
    let source = Source::open_encoded(
        &path,
        Limits {
            index_bytes: max,
            name_bytes: max,
        },
        encoding,
    )?;
    let open_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let (
        version,
        records,
        active,
        deleted,
        mainline,
        moves,
        variations,
        comments,
        nags,
        invalid_text,
    ) = source.read(|s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = AnnotationScratch::default();
        let (
            mut active,
            mut deleted,
            mut mainline,
            mut moves,
            mut variations,
            mut comments,
            mut nags,
            mut invalid_text,
        ) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
        for i in 0..s.len() {
            let h = s.header(i).ok_or(codec::Error::InvalidIndex)?;
            if h.flags() & 8 != 0 {
                deleted += 1;
            } else {
                active += 1;
            }
            for (kind, id) in [0, 0, 1, 2, 3].into_iter().zip(h.name_ids()) {
                let raw = s.names().get(kind, id).ok_or(codec::Error::InvalidName)?;
                if s.names().decode_name(kind, id, raw).is_none() {
                    invalid_text += 1;
                }
            }
            codec::scan_annotated(reader.record_bytes(i)?, &mut scratch, |e| match e {
                AnnotatedEvent::Physical { event, .. } => match event {
                    Event::Move { depth, .. } => {
                        moves += 1;
                        mainline += u64::from(depth == 0);
                    }
                    Event::VariationStart { .. } => variations += 1,
                    Event::Nag(_) => nags += 1,
                    Event::Tag { name, value, .. } => {
                        invalid_text +=
                            u64::from(name.is_some_and(|n| encoding.decode(n).is_none()));
                        invalid_text += u64::from(encoding.decode(value).is_none());
                    }
                    _ => {}
                },
                AnnotatedEvent::Comment { bytes, .. } => {
                    comments += 1;
                    invalid_text += u64::from(encoding.decode(bytes).is_none());
                }
            })?;
        }
        Ok((
            s.index().version(),
            s.len(),
            active,
            deleted,
            mainline,
            moves,
            variations,
            comments,
            nags,
            invalid_text,
        ))
    })?;
    println!(
        "{{\"version\":{version},\"records\":{records},\"active\":{active},\"deleted\":{deleted},\"mainline_moves\":{mainline},\"all_moves\":{moves},\"variations\":{variations},\"comments\":{comments},\"nags\":{nags},\"undecodable_text_observations\":{invalid_text},\"open_ns\":{open_ns},\"scan_ns\":{}}}",
        t.elapsed().as_nanos()
    );
    Ok(())
}

fn qualify5(
    path: &std::path::Path,
    max: usize,
    encoding: TextEncoding,
) -> Result<(), Box<dyn std::error::Error>> {
    let t = Instant::now();
    let mut db = source5::Source::open(
        path,
        source5::Limits {
            index_bytes: max,
            raw_name_bytes: max,
            name_spans: max / 8,
            span_bytes: max,
            body_bytes: 131071,
        },
        encoding,
        None,
    )?;
    let open_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let (
        mut active,
        mut deleted,
        mut mainline,
        mut moves,
        mut variations,
        mut comments,
        mut nags,
        mut invalid_text,
        mut chess960,
    ) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let (records, info) = db.read(None, |s| {
        let mut raw = source5::Scratch::default();
        let mut scratch = AnnotationScratch::default();
        for i in 0..s.len() {
            let record = s.record(i, &mut raw, None)?;
            if record.row_view().flags() & 8 != 0 {
                deleted += 1;
            } else {
                active += 1;
            }
            for raw in record.names() {
                invalid_text += u64::from(encoding.decode(raw).is_none());
            }
            record.scan(&mut scratch, None, |event| match event {
                AnnotatedEvent::Physical { event, .. } => match event {
                    Event::Start { board, .. } => chess960 += u64::from(board.is_chess960()),
                    Event::Move { depth, .. } => {
                        moves += 1;
                        mainline += u64::from(depth == 0);
                    }
                    Event::VariationStart { .. } => variations += 1,
                    Event::Nag(_) => nags += 1,
                    Event::Tag { name, value, .. } => {
                        invalid_text +=
                            u64::from(name.is_some_and(|n| encoding.decode(n).is_none()));
                        invalid_text += u64::from(encoding.decode(value).is_none());
                    }
                    _ => {}
                },
                AnnotatedEvent::Comment { bytes, .. } => {
                    comments += 1;
                    invalid_text += u64::from(encoding.decode(bytes).is_none());
                }
            })?;
        }
        Ok((s.len(), s.names().info().count()))
    })?;
    println!(
        r#"{{"version":500,"records":{records},"active":{active},"deleted":{deleted},"mainline_moves":{mainline},"all_moves":{moves},"variations":{variations},"comments":{comments},"nags":{nags},"undecodable_text_observations":{invalid_text},"chess960":{chess960},"database_info_items":{info},"open_ns":{open_ns},"scan_ns":{}}}"#,
        t.elapsed().as_nanos()
    );
    Ok(())
}
