//! Development oracle adapter: physical SI4 record rewrite, not public writer.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
use codec::{AnnotatedEvent, AnnotationScratch, Event, Index, Names};
use gigachess::move_event::MoveAction;
use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
};
fn hex(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    for b in bytes {
        write!(out, "{b:02x}")?;
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next().ok_or("mode")?;
    let path = PathBuf::from(args.next().ok_or("index")?);
    let raw = fs::read(&path)?;
    let index = Index::parse(&raw)?;
    let v4 = index.version() == 400;
    if !v4 && mode != "inspect" {
        return Err("legacy SI3 diagnostic only permits read".into());
    }
    let name_bytes = fs::read(path.with_extension(if v4 { "sn4" } else { "sn3" }))?;
    let names = Names::parse(&name_bytes)?;
    let data = fs::read(path.with_extension(if v4 { "sg4" } else { "sg3" }))?;
    let mut scratch = AnnotationScratch::default();
    if mode == "inspect" {
        let mut output = BufWriter::new(io::stdout().lock());
        for id in 0..index.len() {
            writeln!(output, "G\t{id}")?;
            let row = index.view(id).ok_or("row")?;
            for (kind, name) in [0, 0, 1, 2, 3].into_iter().zip(row.name_ids()) {
                write!(output, "H\t{kind}\t")?;
                hex(&mut output, names.get(kind, name).ok_or("name")?)?;
                writeln!(output)?;
            }
            let mut io_error = None;
            codec::scan_annotated(index.record(id, &data)?, &mut scratch, |event| {
                if io_error.is_some() {
                    return;
                }
                let result = (|| -> io::Result<()> {
                    match event {
                        AnnotatedEvent::Physical { target, event } => match event {
                            Event::Start { board, .. } => {
                                writeln!(output, "S\t{}", board.to_fen())?
                            }
                            Event::Move {
                                word, depth, facts, ..
                            } => {
                                let m = match facts.action {
                                    MoveAction::Piece {
                                        from,
                                        to,
                                        castle_rook: Some(_),
                                        ..
                                    } => gigachess::Move::quiet(from, to),
                                    _ => word,
                                };
                                writeln!(output, "M\t{}\t{depth}\t{m}", target.0)?;
                            }
                            Event::VariationStart { .. } => writeln!(output, "V\t{}", target.0)?,
                            Event::VariationEnd { .. } => writeln!(output, "E\t{}", target.0)?,
                            Event::Nag(n) => writeln!(output, "N\t{}\t{n}", target.0)?,
                            _ => {}
                        },
                        AnnotatedEvent::Comment { target, bytes } => {
                            write!(output, "C\t{}\t", target.0)?;
                            hex(&mut output, bytes)?;
                            writeln!(output)?;
                        }
                    }
                    Ok(())
                })();
                if let Err(e) = result {
                    io_error = Some(e);
                }
            })
            .map_err(|e| format!("record {id}: {e}"))?;
            if let Some(e) = io_error {
                return Err(e.into());
            }
        }
        output.flush()?;
    } else if mode == "rewrite" || mode == "rebuild" {
        let dest = PathBuf::from(args.next().ok_or("new output directory")?);
        if args.next().is_some() {
            return Err("extra argument".into());
        }
        fs::create_dir(&dest)?;
        let result = rewrite(
            &index,
            &name_bytes,
            &names,
            &data,
            &dest,
            &mut scratch,
            mode == "rebuild",
        );
        if result.is_err() {
            let _ = fs::remove_dir_all(&dest);
        }
        result?;
    } else {
        return Err("mode must be inspect, rewrite or rebuild".into());
    }
    Ok(())
}
fn rewrite(
    index: &Index<'_>,
    names: &[u8],
    decoded_names: &Names,
    data: &[u8],
    dest: &Path,
    scratch: &mut AnnotationScratch,
    rebuild: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Rewrite keeps source index/namebase bytes. Rebuild regenerates
    // all row fields and name frequencies from decoded native facts.
    // Neither is arbitrary portable logical database export.
    let mut idx = BufWriter::new(File::create_new(dest.join("copy.si4"))?);
    let mut body = BufWriter::new(File::create_new(dest.join("copy.sg4"))?);
    let mut name = File::create_new(dest.join("copy.sn4"))?;
    idx.write_all(index.header())?;
    if rebuild {
        let mut out = Vec::new();
        codec::rebuild_names4(decoded_names, index, &mut out)?;
        name.write_all(&out)?;
    } else {
        name.write_all(names)?;
    }
    let mut offset = 0u64;
    let mut out = Vec::new();
    let mut changed = 0usize;
    for id in 0..index.len() {
        let original = index.record(id, data)?;
        codec::rewrite_sparse_record(original, scratch, &mut out)
            .map_err(|e| format!("record {id}: {e}"))?;
        changed += usize::from(original != out);
        if out.len() >= 1 << 17 || offset + out.len() as u64 > 1u64 << 32 {
            return Err("SI4 size limit".into());
        }
        let row = if rebuild {
            let mut e = index.entry(id).ok_or("row")?;
            e.offset = offset;
            e.length = out.len() as u32;
            codec::encode_index4(e)?
        } else {
            let mut row: [u8; 47] = index.raw_entry(id).ok_or("row")?.try_into()?;
            row[..4].copy_from_slice(&(offset as u32).to_be_bytes());
            row[4..6].copy_from_slice(&(out.len() as u16).to_be_bytes());
            row[6] = (row[6] & 0x7f) | (((out.len() >> 16) as u8) << 7);
            row
        };
        body.write_all(&out)?;
        idx.write_all(&row)?;
        offset += out.len() as u64;
    }
    body.flush()?;
    idx.flush()?;
    name.sync_all()?;
    body.get_ref().sync_all()?;
    idx.get_ref().sync_all()?;
    println!(
        "records={} rewritten_body_differences={changed}",
        index.len()
    );
    Ok(())
}
