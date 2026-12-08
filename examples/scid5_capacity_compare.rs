//! Exhaustive capacity byte-stream parity, not a timed benchmark.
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
use chessdb::{
    GameId,
    metadata::{CountUnit, MetadataView, NumberField, PlayerSide, RatingKind, TextField},
    query::Snapshot,
    record::{Cancel, Line, Start},
};
use gigachess::{
    Board, Move,
    move_event::{MoveAction, MoveEvent},
};
use std::{
    fmt::Write,
    io::{self, Write as IoWrite},
    path::PathBuf,
};

#[derive(Default)]
struct MoveText {
    bytes: [u8; 5],
    len: usize,
}
impl Write for MoveText {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        let dest = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        dest.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

struct Sink {
    bytes: Vec<u8>,
    moves: u64,
    comments: u64,
    nags: u64,
    variations: u64,
}
impl Sink {
    fn new() -> Self {
        Self {
            bytes: Vec::new(),
            moves: 0,
            comments: 0,
            nags: 0,
            variations: 0,
        }
    }
    fn byte(&mut self, c: u8) {
        self.bytes.push(c);
    }
    fn number(&mut self, n: u64) {
        for b in n.to_le_bytes() {
            self.byte(b);
        }
    }
    fn text(&mut self, s: &[u8]) {
        self.number(s.len() as u64);
        self.bytes.extend_from_slice(s);
    }
    fn comments(&mut self, v: &[String]) {
        for s in v {
            if !s.is_empty() {
                self.byte(b'C');
                self.text(s.as_bytes());
                self.comments += 1;
            }
        }
    }
    fn move_token(&mut self, mv: Move, facts: MoveEvent) {
        let displayed = match facts.action {
            MoveAction::Piece {
                from,
                to,
                castle_rook: Some(_),
                ..
            } => Move::quiet(from, to),
            _ => mv,
        };
        let mut text = MoveText::default();
        write!(&mut text, "{displayed}").unwrap();
        self.byte(b'M');
        if &text.bytes[..text.len] == b"--" {
            self.text(b"0000");
        } else {
            self.text(&text.bytes[..text.len]);
        }
        self.moves += 1;
    }
    fn line(&mut self, l: &Line, mut board: Board, full: bool) -> Result<(), source::Error> {
        if full {
            self.comments(&l.initial_comments);
        }
        for n in &l.moves {
            let mv = Move::from_word(n.word);
            let facts = MoveEvent::from_validated(&board, mv).ok_or(codec::Error::InvalidMove)?;
            self.move_token(mv, facts);
            if full {
                assert!(n.annotation.before.is_empty());
                self.comments(&n.annotation.after);
                for nag in &n.annotation.nags {
                    self.byte(b'N');
                    self.number(u64::from(*nag));
                    self.nags += 1;
                }
                for alt in &n.alternatives {
                    self.byte(b'V');
                    self.variations += 1;
                    self.line(alt, board, true)?;
                    self.byte(b'E');
                }
            }
            board.play(mv).map_err(|_| codec::Error::InvalidMove)?;
        }
        Ok(())
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    let mut db = source5::Source::open(
        &path,
        source5::Limits::capacity(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    let mut sink = Sink::new();
    let mut output = io::BufWriter::with_capacity(1 << 20, io::stdout().lock());
    let records = db.read(None, |s| {
        let mut raw = source5::Scratch::default();
        let mut logical = logical_reader::Scratch::default();
        let cancel = Cancel::default();
        for i in 0..s.len() {
            let r = s.record(i, &mut raw, None)?;
            let h = r.row_view();
            let (p, _) = logical_reader::project5(
                GameId(i as u64),
                Snapshot {
                    source: [1; 16],
                    generation: 0,
                },
                h,
                r.names(),
                r.encoding(),
                r.body(),
                &mut logical,
                &cancel,
            )
            .map_err(|e| source::Error::Io(io::Error::other(format!("record {i}: {e}"))))?;
            let native =
                metadata_projection::HeaderView5::new5(h, r.names().map(Some), r.encoding());
            for field in [
                TextField::White,
                TextField::Black,
                TextField::Event,
                TextField::Site,
                TextField::Round,
                TextField::Eco,
            ] {
                assert_eq!(p.text(field), native.text(field), "record {i}: {field:?}");
            }
            assert_eq!(p.date(), native.date(), "date {i}");
            assert_eq!(p.event_date(), native.event_date(), "event date {i}");
            assert_eq!(p.score(), native.score(), "score {i}");
            assert_eq!(p.eco_code(), native.eco_code(), "ECO {i}");
            assert_eq!(
                p.number(NumberField::Year),
                native.number(NumberField::Year),
                "year {i}"
            );
            assert_eq!(
                p.reported_count(CountUnit::Plies),
                native.reported_count(CountUnit::Plies),
                "count {i}"
            );
            for side in [PlayerSide::White, PlayerSide::Black] {
                for kind in RatingKind::all() {
                    assert_eq!(
                        p.rating(side, kind),
                        native.rating(side, kind),
                        "record {i}: {side:?} {kind:?}"
                    );
                }
            }
            let board = p
                .game
                .start
                .board()
                .map_err(|e| source::Error::Io(io::Error::other(e.to_string())))?;
            if h.chess960() || board.is_chess960() {
                return Err(codec::Error::UnsupportedVariant.into());
            }
            sink.bytes.clear();
            sink.byte(b'G');
            sink.number(i as u64);
            for v in h.scalar_fields() {
                sink.number(v);
            }
            for name in r.names() {
                sink.text(name);
            }
            sink.byte(b'S');
            if matches!(p.game.start, Start::Standard) {
                sink.text(b"standard");
            } else {
                sink.text(board.to_fen().as_bytes());
            }
            for (k, v) in &p.game.header.tags {
                if matches!(k.as_str(), "FEN" | "SetUp" | "Setup" | "Variant") {
                    continue;
                }
                sink.byte(b'T');
                sink.text(k.as_bytes());
                sink.text(v.as_bytes());
            }
            sink.byte(b'L');
            sink.line(&p.game.line, board, true)?;
            sink.byte(b'Z');
            output.write_all(&sink.bytes).map_err(source::Error::Io)?;
            if (i + 1) % 100_000 == 0 {
                eprintln!("ScidVault native records: {}", i + 1);
            }
        }
        Ok(s.len())
    })?;
    output.flush()?;
    eprintln!(
        "complete records={records} moves={} comments={} nags={} variations={}",
        sink.moves, sink.comments, sink.nags, sink.variations
    );
    Ok(())
}
