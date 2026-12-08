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
use codec::{AnnotatedEvent, Event};
use source::Member;
use std::{
    io::{self, BufWriter, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("SI5 index")?);
    if !path
        .extension()
        .and_then(|v| v.to_str())
        .is_some_and(|v| v.eq_ignore_ascii_case("si5"))
    {
        return Err("expected SI5 index".into());
    }
    let mut index_member = Member::open(path.clone())?;
    let mut name_member = Member::open(path.with_extension("sn5"))?;
    let mut game_member = Member::open(path.with_extension("sg5"))?;
    let index = index_member.read_all(512 * 1024 * 1024)?;
    let view = si5::Index::parse(&index).map_err(|e| format!("{e:?}"))?;
    let sn = name_member.read_all(256 * 1024 * 1024)?;
    let names = si5::Names::parse_bounded(&sn, 10_000_000, 256 * 1024 * 1024)
        .map_err(|e| format!("{e:?}"))?;
    let mut body = Vec::new();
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
            .body_range(game_member.len())
            .map_err(|e| format!("record {id}: {e:?}"))?;
        game_member.read_bounded_at(r, 131071, &mut body)?;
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
        codec::scan_annotated_with_variant::<true>(&body, &mut scratch, row.chess960, |item| {
            if err.is_some() {
                return;
            }
            let res = (|| -> io::Result<()> {
                match item {
                    AnnotatedEvent::Physical { target, event } => match event {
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
    index_member.check()?;
    name_member.check()?;
    game_member.check()?;
    output.flush()?;
    eprintln!(
        "records={} database_info_items={}",
        view.len(),
        names.info().count()
    );
    Ok(())
}
