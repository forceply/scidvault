//! Test-only SI5 physical reader. Never a public driver or a logical writer.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/research/scid5.rs"]
mod scid5_research;
use scid5_research as si5;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;
use codec::{AnnotatedEvent, Event};
use source::Member;
use std::{
    io::{self, BufWriter, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let first = args.next().ok_or("SI5 index")?;
    let raw_only = first == "--raw-index";
    let names_only = first == "--raw-names";
    let path = if raw_only || names_only {
        PathBuf::from(args.next().ok_or("SI5 index")?)
    } else {
        PathBuf::from(first)
    };
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    if !path
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|v| v.eq_ignore_ascii_case("si5"))
    {
        return Err("expected SI5 index".into());
    }
    if !raw_only && !names_only {
        let mut db = source5::Source::open(
            &path,
            source5::Limits::default(),
            codec::TextEncoding::Utf8,
            None,
        )?;
        db.read(None, |session| Ok(export(session)))??;
        return Ok(());
    }
    let mut index_member = Member::open(path.clone())?;
    let index = index_member.read_all(512 * 1024 * 1024)?;
    let view = si5::Index::parse(&index).map_err(|e| format!("{e:?}"))?;
    if raw_only {
        let mut output = BufWriter::new(io::stdout().lock());
        for id in 0..view.len() {
            let row = view.view(id).ok_or("row")?;
            let (offset, length) = row.location();
            let mut fields = Vec::with_capacity(32);
            fields.extend(row.ids().map(u64::from));
            fields.extend(row.counts().map(u64::from));
            fields.push(u64::from(row.chess960()));
            fields.extend(row.dates().map(u64::from));
            fields.extend(row.ratings().map(u64::from));
            fields.extend(row.rating_types().map(u64::from));
            fields.extend([
                u64::from(row.flags()),
                u64::from(row.reported_plies()),
                offset,
                u64::from(length),
                u64::from(row.stored_line()),
                u64::from(row.material()),
                u64::from(row.score()),
                u64::from(row.eco()),
            ]);
            fields.extend(row.home_pawn_data().map(u64::from));
            writeln!(output, "{fields:?}")?;
        }
        index_member.check()?;
        output.flush()?;
        return Ok(());
    }
    let mut name_member = Member::open(path.with_extension("sn5"))?;
    let sn = name_member.read_all(256 * 1024 * 1024)?;
    let names = si5::Names::parse_bounded(&sn, 10_000_000, 256 * 1024 * 1024)
        .map_err(|e| format!("{e:?}"))?;
    if names_only {
        let mut output = BufWriter::new(io::stdout().lock());
        for kind in 0..4 {
            let mut id = 0;
            while let Some(raw) = names.get(kind, id) {
                write!(output, "N\t{kind}\t{id}\t")?;
                for byte in raw {
                    write!(output, "{byte:02x}")?;
                }
                writeln!(output)?;
                id += 1;
            }
        }
        for item in names.info_history() {
            write!(output, "D\t")?;
            for byte in item.raw {
                write!(output, "{byte:02x}")?;
            }
            writeln!(output)?;
        }
        for key in si5::InfoKey::ALL {
            if let Some(raw) = names.latest_info(key) {
                write!(output, "L\t{}\t", std::str::from_utf8(key.prefix())?)?;
                for byte in raw {
                    write!(output, "{byte:02x}")?;
                }
                writeln!(output)?;
            }
        }
        index_member.check()?;
        name_member.check()?;
        output.flush()?;
        return Ok(());
    }
    Ok(())
}
fn export(session: &mut source5::Session<'_>) -> Result<(), Box<dyn std::error::Error>> {
    let mut record_scratch = source5::Scratch::default();
    let mut scratch = codec::AnnotationScratch::default();
    let mut output = BufWriter::new(io::stdout().lock());
    for id in 0..session.len() {
        let record = session
            .record(id, &mut record_scratch, None)
            .map_err(|e| format!("record {id}: {e}"))?;
        let row = record.row();
        writeln!(output, "G\t{id}")?;
        for (kind, raw) in [0, 0, 1, 2, 3].into_iter().zip(record.names()) {
            write!(output, "H\t{kind}\t")?;
            for b in raw {
                write!(output, "{b:02x}")?;
            }
            writeln!(output)?;
        }
        writeln!(
            output,
            "I\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            u8::from(row.chess960),
            row.dates[0],
            row.dates[1],
            row.ratings[0],
            row.ratings[1],
            row.rating_types[0],
            row.rating_types[1],
            row.flags,
            row.plies,
            row.result,
            row.eco,
            row.counts[0],
            row.counts[1],
            row.counts[2],
            row.material
        )?;
        let mut err = None;
        record
            .scan(&mut scratch, None, |item| {
                if err.is_some() {
                    return;
                }
                let res = (|| -> io::Result<()> {
                    match item {
                        AnnotatedEvent::Physical { target, event } => match event {
                            Event::Tag { code, name, value } => {
                                write!(output, "T\t{code}\t")?;
                                for byte in name.unwrap_or_default() {
                                    write!(output, "{byte:02x}")?;
                                }
                                write!(output, "\t")?;
                                for byte in value {
                                    write!(output, "{byte:02x}")?;
                                }
                                writeln!(output)?;
                            }
                            Event::Start { board, .. } => writeln!(
                                output,
                                "S\t{}\t{}",
                                board.to_fen(),
                                u8::from(board.is_chess960())
                            )?,
                            Event::Move { word, depth, .. } => {
                                writeln!(output, "M\t{}\t{depth}\t{}", target.0, word)?
                            }
                            Event::VariationStart { .. } => writeln!(output, "V\t{}", target.0)?,
                            Event::VariationEnd { .. } => writeln!(output, "E\t{}", target.0)?,
                            Event::Nag(n) => writeln!(output, "N\t{}\t{n}", target.0)?,
                            _ => {}
                        },
                        AnnotatedEvent::Comment { target, bytes } => {
                            write!(output, "C\t{}\t", target.0)?;
                            for b in bytes {
                                write!(output, "{b:02x}")?;
                            }
                            writeln!(output)?;
                        }
                    }
                    Ok(())
                })();
                if let Err(e) = res {
                    err = Some(e);
                }
            })
            .map_err(|e| format!("record {id}: {e}"))?;
        if let Some(e) = err {
            return Err(e.into());
        }
    }
    output.flush()?;
    eprintln!(
        "records={} database_info_items={}",
        session.len(),
        session.names().info().count()
    );
    Ok(())
}
