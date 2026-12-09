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
use chessdb::{
    GameId,
    query::Snapshot,
    record::{Cancel, Line},
};
use gigachess::{
    Board, Move,
    move_event::{MoveAction, MoveEvent},
};
use std::{fmt::Write, path::PathBuf, time::Instant};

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
    hash: u64,
    moves: u64,
    comments: u64,
    nags: u64,
    variations: u64,
}
impl Sink {
    fn new() -> Self {
        Self {
            hash: 14695981039346656037,
            moves: 0,
            comments: 0,
            nags: 0,
            variations: 0,
        }
    }
    fn byte(&mut self, c: u8) {
        self.hash = (self.hash ^ u64::from(c)).wrapping_mul(1099511628211);
    }
    fn number(&mut self, n: u64) {
        for b in n.to_le_bytes() {
            self.byte(b);
        }
    }
    fn text(&mut self, s: &[u8]) {
        self.number(s.len() as u64);
        for &b in s {
            self.byte(b);
        }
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
            board.play_fast(mv).map_err(|_| codec::Error::InvalidMove)?;
        }
        Ok(())
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let mode = args.next().ok_or("mode")?;
    if !["header", "mainline", "tree", "fast-mainline"]
        .iter()
        .any(|x| mode == *x)
    {
        return Err("mode".into());
    }
    let t = Instant::now();
    let db = source5::Source::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    let open_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let mut sink = Sink::new();
    let records = db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut logical = logical_reader::Scratch::default();
        let mut annotations = codec::AnnotationScratch::default();
        let cancel = Cancel::default();
        for i in 0..s.len() {
            let h = s.row(i).ok_or(codec::Error::InvalidIndex)?;
            sink.byte(b'G');
            sink.number(i as u64);
            if mode == "header" {
                for v in h.scalar_fields() {
                    sink.number(v);
                }
                for (k, id) in [0, 0, 1, 2, 3].into_iter().zip(h.ids()) {
                    sink.text(s.names().get(k, id).ok_or(codec::Error::InvalidName)?);
                }
            } else if mode == "fast-mainline" {
                let r = reader.record_input(i)?;
                if r.row_view().chess960() {
                    return Err(codec::Error::UnsupportedVariant.into());
                }
                let mut variant = false;
                codec::scan_projection_cancelable::<true>(
                    r.body(),
                    &mut annotations,
                    r.row_view().chess960(),
                    None,
                    |e| {
                        if let codec::AnnotatedProjection::Physical { event, .. } = e {
                            match event {
                                codec::ProjectionEvent::Start { board, .. } => {
                                    variant = board.is_chess960()
                                }
                                codec::ProjectionEvent::Move {
                                    word,
                                    facts,
                                    depth: 0,
                                    ..
                                } => sink.move_token(word, facts),
                                _ => {}
                            }
                        }
                    },
                )?;
                if variant {
                    return Err(codec::Error::UnsupportedVariant.into());
                }
            } else {
                let r = reader.record_input(i)?;
                let (p, _) = logical_reader::project5(
                    GameId(i as u64),
                    Snapshot {
                        source: [1; 16],
                        generation: 0,
                    },
                    r.row_view(),
                    r.names(),
                    r.encoding(),
                    r.body(),
                    &mut logical,
                    &cancel,
                )
                .map_err(|e| {
                    source::Error::Io(std::io::Error::other(format!("logical record {i}: {e}")))
                })?;
                let board = p
                    .game
                    .start
                    .board()
                    .map_err(|e| source::Error::Io(std::io::Error::other(e.to_string())))?;
                if board.is_chess960() {
                    return Err(codec::Error::UnsupportedVariant.into());
                }
                sink.line(&p.game.line, board, mode == "tree")?;
            }
            sink.byte(b'Z');
        }
        Ok(s.len())
    })?;
    let scan_ns = t.elapsed().as_nanos();
    println!(
        r#"{{"records":{records},"moves":{},"comments":{},"nags":{},"variations":{},"digest":"{:016x}","open_ns":{open_ns},"scan_ns":{scan_ns}}}"#,
        sink.moves, sink.comments, sink.nags, sink.variations, sink.hash
    );
    Ok(())
}
