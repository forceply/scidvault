//! Test-only SI5 physical reader. Never a public driver or a logical writer.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/research/scid5.rs"]
mod si5;
use codec::{AnnotatedEvent, Event};
use std::{
    fs,
    io::{self, BufWriter, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("SI5 index")?);
    let index = fs::read(&path)?;
    let view = si5::Index::parse(&index).map_err(|e| format!("{e:?}"))?;
    let sn = fs::read(path.with_extension("sn5"))?;
    let names = si5::Names::parse(&sn, 10_000_000).map_err(|e| format!("{e:?}"))?;
    let sg = fs::read(path.with_extension("sg5"))?;
    let mut scratch = codec::AnnotationScratch::default();
    let mut output = BufWriter::new(io::stdout().lock());
    for id in 0..view.len() {
        let row = view.row(id).ok_or("row")?;
        names
            .validate(row)
            .map_err(|e| format!("record {id}: {e:?}"))?;
        let p = id * 56;
        assert_eq!(
            row.encode().map_err(|e| format!("{e:?}"))?,
            index[p..p + 56]
        );
        let r = row
            .body_range(sg.len() as u64)
            .map_err(|e| format!("record {id}: {e:?}"))?;
        writeln!(output, "G\t{id}")?;
        for (kind, n) in [0, 0, 1, 2, 3].into_iter().zip(row.ids) {
            write!(output, "H\t{kind}\t")?;
            for b in names.get(kind, n).ok_or("name")? {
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
        codec::scan_annotated_with_variant::<true>(
            &sg[r.start as usize..r.end as usize],
            &mut scratch,
            row.chess960,
            |item| {
                if err.is_some() {
                    return;
                }
                let res = (|| -> io::Result<()> {
                    match item {
                        AnnotatedEvent::Physical { target, event } => match event {
                            Event::Start { board, .. } => {
                                writeln!(output, "S\t{}", board.to_fen())?
                            }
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
            },
        )
        .map_err(|e| format!("record {id}: {e}"))?;
        if let Some(e) = err {
            return Err(e.into());
        }
    }
    output.flush()?;
    eprintln!(
        "records={} database_info_items={}",
        view.len(),
        names.info().count()
    );
    Ok(())
}
