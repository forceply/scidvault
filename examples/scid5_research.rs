//! Test-only SI5 physical reader. Never a public driver or a logical writer.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
use codec::si5;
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
use chessdb::{
    GameId,
    metadata::{CountUnit, Fact, MetadataView, NumberField, PlayerSide, TextField},
    query::Snapshot,
    record::{Cancel, Line},
};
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
    let owned = first == "--owned";
    let path = if raw_only || names_only || owned {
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
            if std::env::var_os("SCID5_LARGE_CORPUS").as_deref() == Some(std::ffi::OsStr::new("1"))
            {
                source5::Limits::capacity()
            } else {
                source5::Limits::default()
            },
            codec::TextEncoding::Utf8,
            None,
        )?;
        db.read(None, |session| Ok(export(session, owned)))??;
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
fn export(
    session: &mut source5::Session<'_>,
    owned: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut record_scratch = source5::Scratch::default();
    let mut scratch = codec::AnnotationScratch::default();
    let mut output = BufWriter::new(io::stdout().lock());
    let mut logical = logical_reader::Scratch::default();
    let cancel = Cancel::default();
    for id in 0..session.len() {
        let record = session
            .record(id, &mut record_scratch, None)
            .map_err(|e| format!("record {id}: {e}"))?;
        let row = record.row();
        writeln!(output, "G\t{id}")?;
        if !owned {
            for (kind, raw) in [0, 0, 1, 2, 3].into_iter().zip(record.names()) {
                write!(output, "H\t{kind}\t")?;
                for b in raw {
                    write!(output, "{b:02x}")?;
                }
                writeln!(output)?;
            }
        }
        // Physical fields not present in ChessDB remain raw row evidence.
        // In owned mode the logical metadata is independently checked below.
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
        if owned {
            let (projected, _) = logical_reader::project5(
                GameId(id as u64),
                Snapshot {
                    source: [42; 16],
                    generation: 0,
                },
                record.row_view(),
                record.names(),
                record.encoding(),
                record.body(),
                &mut logical,
                &cancel,
            )
            .map_err(|e| format!("owned record {id}: {e}"))?;
            let native = metadata_projection::HeaderView5::new5(
                record.row_view(),
                record.names().map(Some),
                record.encoding(),
            );
            for (kind, field) in [
                TextField::White,
                TextField::Black,
                TextField::Event,
                TextField::Site,
                TextField::Round,
            ]
            .into_iter()
            .enumerate()
            {
                let fact = projected.text(field);
                assert_eq!(fact, native.text(field), "owned text record {id}");
                let value = match fact {
                    Fact::Value(text) => text,
                    Fact::Missing => "?",
                    _ => return Err(format!("owned text {id}").into()),
                };
                write!(output, "H\t{kind}\t")?;
                hex(&mut output, value.as_bytes())?;
                writeln!(output)?;
            }
            assert_eq!(projected.date(), native.date(), "date {id}");
            assert_eq!(
                projected.event_date(),
                native.event_date(),
                "event date {id}"
            );
            assert_eq!(projected.score(), native.score(), "result {id}");
            assert_eq!(projected.eco_code(), native.eco_code(), "ECO {id}");
            assert_eq!(
                projected.text(TextField::Eco),
                native.text(TextField::Eco),
                "ECO text {id}"
            );
            assert_eq!(
                projected.reported_count(CountUnit::Plies),
                native.reported_count(CountUnit::Plies),
                "plies {id}"
            );
            for field in [
                NumberField::WhiteElo,
                NumberField::BlackElo,
                NumberField::Year,
            ] {
                assert_eq!(projected.number(field), native.number(field), "number {id}");
            }
            for (side, code) in [PlayerSide::White, PlayerSide::Black]
                .into_iter()
                .zip(row.rating_types)
            {
                let kind = metadata_projection::rating_kind(code).ok_or("rating type")?;
                if let Fact::Value(value) = native.rating(side, kind) {
                    assert_eq!(
                        projected.rating(side, kind),
                        Fact::Value(value),
                        "rating {id}"
                    );
                }
            }
            // Missing supported non-Elo domains are not represented by the
            // provisional owned ChessDB contract. Only present values tested.
            for (key, value) in &projected.game.header.tags {
                write!(output, "T\t{}\t", key.len())?;
                hex(&mut output, key.as_bytes())?;
                write!(output, "\t")?;
                hex(&mut output, value.as_bytes())?;
                writeln!(output)?;
            }
            let board = projected.game.start.board()?;
            writeln!(
                output,
                "S\t{}\t{}",
                board.to_fen(),
                u8::from(board.is_chess960())
            )?;
            assert_eq!(
                projected.game.header.mainline_plies as usize,
                projected.game.line.moves.len()
            );
            owned_line(&mut output, &projected.game.line, board, 0, &mut 0)?;
            continue;
        }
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

fn hex(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    for byte in bytes {
        write!(out, "{byte:02x}")?;
    }
    Ok(())
}
fn owned_comment(out: &mut impl Write, slot: u32, text: &str) -> io::Result<()> {
    write!(out, "C\t{slot}\t")?;
    hex(out, text.as_bytes())?;
    writeln!(out)
}
fn owned_line(
    out: &mut impl Write,
    line: &Line,
    mut board: gigachess::Board,
    depth: usize,
    slot: &mut u32,
) -> Result<(), Box<dyn std::error::Error>> {
    for comment in &line.initial_comments {
        owned_comment(out, *slot, comment)?;
    }
    for node in &line.moves {
        assert!(node.annotation.before.is_empty());
        let mv = gigachess::Move::from_word(node.word);
        *slot += 1;
        let here = *slot;
        writeln!(out, "M\t{here}\t{depth}\t{mv}")?;
        for comment in &node.annotation.after {
            owned_comment(out, here, comment)?;
        }
        for nag in &node.annotation.nags {
            writeln!(out, "N\t{here}\t{nag}")?;
        }
        for alt in &node.alternatives {
            *slot += 1;
            writeln!(out, "V\t{}", *slot)?;
            owned_line(out, alt, board, depth + 1, slot)?;
            writeln!(out, "E\t{here}")?;
        }
        board.play(mv).map_err(|_| "owned board replay")?;
    }
    Ok(())
}
