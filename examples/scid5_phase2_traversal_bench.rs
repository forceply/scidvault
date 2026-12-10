//! Room 2 first-party traversal diagnostic. Not a cross-reader equivalence claim.
//! Each mode reads the same records in the same warm session. Only compare
//! equal fingerprints within the same sink group; raw/owned/materialization
//! and UCI formatting boundaries are deliberately reported separately.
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

use chessdb::{GameId, query::Snapshot, record::Cancel};
use codec::{AnnotatedProjection, ProjectionEvent};
use gigachess::{
    Board, Move,
    move_event::{MoveAction, MoveEvent},
};
use std::{fmt::Write, hint::black_box, path::PathBuf, time::Instant};

struct MoveText {
    bytes: [u8; 5],
    len: usize,
}
impl Write for MoveText {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(std::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

struct Sink {
    digest: u64,
    moves: u64,
    bytes: u64,
}
impl Sink {
    fn new() -> Self {
        Self {
            digest: 0xcbf29ce484222325,
            moves: 0,
            bytes: 0,
        }
    }
    fn mix(&mut self, n: u64) {
        self.digest = (self.digest ^ n).wrapping_mul(1099511628211);
    }
    fn text(&mut self, b: &[u8]) {
        self.mix(b.len() as u64);
        for &v in b {
            self.mix(u64::from(v));
        }
    }
    fn start(&mut self, board: &Board) {
        self.text(&board.to_board96().expect("validated start board"));
    }
    fn word(&mut self, word: u16) {
        self.mix(u64::from(word));
        self.moves += 1;
    }
    fn uci(&mut self, mv: Move, facts: MoveEvent) {
        let displayed = match facts.action {
            MoveAction::Piece {
                from,
                to,
                castle_rook: Some(_),
                ..
            } => Move::quiet(from, to),
            _ => mv,
        };
        let mut text = MoveText {
            bytes: [0; 5],
            len: 0,
        };
        write!(&mut text, "{displayed}").expect("bounded canonical move text");
        self.text(&text.bytes[..text.len]);
        self.moves += 1;
    }
    fn event(&mut self, item: AnnotatedProjection<'_, '_>) {
        match item {
            AnnotatedProjection::Comment { target, bytes } => {
                self.mix(0);
                self.mix(u64::from(target.0));
                self.text(bytes);
            }
            AnnotatedProjection::Physical { target, event } => {
                self.mix(1);
                self.mix(u64::from(target.0));
                match event {
                    ProjectionEvent::Tag { code, name, value } => {
                        self.mix(2);
                        self.mix(u64::from(code));
                        self.mix(u64::from(name.is_some()));
                        if let Some(name) = name {
                            self.text(name);
                        }
                        self.text(value);
                    }
                    ProjectionEvent::Start { flags, board } => {
                        self.mix(3);
                        self.mix(u64::from(flags));
                        self.start(board);
                    }
                    ProjectionEvent::Move {
                        word,
                        ply,
                        depth,
                        facts,
                    } => {
                        black_box(facts);
                        self.mix(4);
                        self.mix(u64::from(ply));
                        self.mix(depth as u64);
                        self.word(word.word());
                    }
                    ProjectionEvent::Nag(n) => {
                        self.mix(5);
                        self.mix(u64::from(n));
                    }
                    ProjectionEvent::CommentMark => self.mix(6),
                    ProjectionEvent::VariationStart { ply } => {
                        self.mix(7);
                        self.mix(u64::from(ply));
                    }
                    ProjectionEvent::VariationEnd { ply } => {
                        self.mix(8);
                        self.mix(u64::from(ply));
                    }
                    ProjectionEvent::CommentBytes { bytes, ply } => {
                        self.mix(9);
                        self.mix(u64::from(ply));
                        self.text(bytes);
                    }
                }
            }
        }
    }
}

const MODES: [(&str, usize); 16] = [
    ("raw", 0),
    ("full-cache-events", 1),
    ("projection-events", 1),
    ("stream-moves2", 2),
    ("borrowed-moves2", 2),
    ("owned-to-moves2", 2),
    ("stream-uci", 3),
    ("prepared-sink-only", 2),
    ("prepared-checked-replay", 2),
    ("prepared-event-and-replay", 2),
    ("prepared-full-cache-replay", 2),
    ("physical-tree-moves2", 4),
    ("prepared-tree-sink", 4),
    ("prepared-tree-checked", 4),
    ("prepared-tree-event-checked", 4),
    ("alternate-checked-tree", 4),
];

fn pass(db: &source5::Source, mode: usize) -> Result<(usize, u64, u64, u64), source::Error> {
    db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut ann = codec::AnnotationScratch::default();
        let mut mainline = source5::MainlineScratch::default();
        let mut owned = logical_reader::Scratch::default();
        let cancel = Cancel::default();
        let mut sink = Sink::new();
        for i in 0..s.len() {
            let r = reader.record_input(i)?;
            sink.mix(i as u64);
            sink.bytes += r.body().len() as u64;
            let start_moves = sink.moves;
            match mode {
                0 => {
                    black_box(r.body());
                }
                1 => codec::scan_annotated_variant_cancelable::<true>(
                    r.body(),
                    &mut ann,
                    r.row_view().chess960(),
                    None,
                    |event| sink.event(event.into()),
                )?,
                2 => codec::scan_projection_cancelable::<true>(
                    r.body(),
                    &mut ann,
                    r.row_view().chess960(),
                    None,
                    |event| sink.event(event),
                )?,
                3 | 6 => codec::scan_projection_cancelable::<true>(
                    r.body(),
                    &mut ann,
                    r.row_view().chess960(),
                    None,
                    |event| {
                        if let AnnotatedProjection::Physical { event, .. } = event {
                            match event {
                                ProjectionEvent::Start { board, .. } => sink.start(board),
                                ProjectionEvent::Move {
                                    word,
                                    depth: 0,
                                    facts,
                                    ..
                                } => {
                                    if mode == 3 {
                                        sink.word(word.word());
                                    } else {
                                        sink.uci(word, facts);
                                    }
                                }
                                _ => {}
                            }
                        }
                    },
                )?,
                4 => {
                    let result = r.mainline(&mut mainline, None)?;
                    sink.start(&result.start);
                    for &word in result.words {
                        sink.word(word);
                    }
                }
                5 => {
                    let (result, _) = logical_reader::project5(
                        GameId(i as u64),
                        Snapshot {
                            source: [1; 16],
                            generation: 0,
                        },
                        r.row_view(),
                        r.names(),
                        r.encoding(),
                        r.body(),
                        &mut owned,
                        &cancel,
                    )
                    .map_err(|e| source::Error::Io(std::io::Error::other(e.to_string())))?;
                    let start = result
                        .game
                        .start
                        .board()
                        .map_err(|e| source::Error::Io(std::io::Error::other(e.to_string())))?;
                    sink.start(&start);
                    for node in &result.game.line.moves {
                        sink.word(node.word);
                    }
                }
                _ => unreachable!(),
            }
            sink.mix(sink.moves - start_moves);
        }
        Ok((s.len(), sink.moves, sink.bytes, sink.digest))
    })
}

// Diagnostic preparation only: checked physical decoding is charged
// separately. These in-memory mainlines do not represent owned trees or
// authorize skipping native suffix/variation validation in production.
struct Prepared {
    start: Board,
    words: Vec<u16>,
    physical_bytes: u64,
}

fn prepare(db: &source5::Source) -> Result<Vec<Prepared>, source::Error> {
    db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = source5::MainlineScratch::default();
        let mut records = Vec::new();
        records
            .try_reserve_exact(s.len())
            .map_err(|_| source::Error::ResourceLimit)?;
        for i in 0..s.len() {
            let record = reader.record_input(i)?;
            let view = record.mainline(&mut scratch, None)?;
            let mut words = Vec::new();
            words
                .try_reserve_exact(view.words.len())
                .map_err(|_| source::Error::ResourceLimit)?;
            words.extend_from_slice(view.words);
            records.push(Prepared {
                start: view.start,
                words,
                physical_bytes: record.body().len() as u64,
            });
        }
        Ok(records)
    })
}

fn prepared_pass(
    records: &[Prepared],
    mode: usize,
) -> Result<(usize, u64, u64, u64), source::Error> {
    let mut sink = Sink::new();
    for (id, record) in records.iter().enumerate() {
        sink.mix(id as u64);
        sink.bytes += record.physical_bytes;
        let start_moves = sink.moves;
        sink.start(&record.start);
        let mut board = record.start;
        for &word in &record.words {
            let mv = Move::from_word(word);
            match mode {
                7 => {}
                8 => {
                    board.play_fast(mv).map_err(|_| codec::Error::InvalidMove)?;
                }
                9 => {
                    black_box(
                        MoveEvent::from_validated(&board, mv).ok_or(codec::Error::InvalidMove)?,
                    );
                    board.play_fast(mv).map_err(|_| codec::Error::InvalidMove)?;
                }
                10 => {
                    board.play(mv).map_err(|_| codec::Error::InvalidMove)?;
                }
                _ => unreachable!(),
            }
            sink.word(word);
        }
        black_box(board);
        sink.mix(sink.moves - start_moves);
    }
    Ok((records.len(), sink.moves, sink.bytes, sink.digest))
}

// Retain the physical branch sequence, not a normalized logical tree.
// This is a diagnostic only. Full physical validation is charged during
// preparation; checked canonical replay cannot replace that validation.
#[derive(Clone, Copy)]
enum TreeOp {
    Move(u16),
    Enter,
    Leave,
}
impl TreeOp {
    fn digest(self, sink: &mut Sink) {
        match self {
            Self::Move(word) => {
                sink.mix(1);
                sink.word(word);
            }
            Self::Enter => sink.mix(2),
            Self::Leave => sink.mix(3),
        }
    }
}
struct PreparedTree {
    start: Board,
    ops: Vec<TreeOp>,
    physical_bytes: u64,
}
fn prepare_tree(db: &source5::Source) -> Result<Vec<PreparedTree>, source::Error> {
    db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = codec::AnnotationScratch::default();
        let mut records = Vec::new();
        records
            .try_reserve_exact(s.len())
            .map_err(|_| source::Error::ResourceLimit)?;
        for i in 0..s.len() {
            let r = reader.record_input(i)?;
            let mut start = None;
            let mut ops = Vec::new();
            let mut failed = false;
            codec::scan_projection_cancelable::<true>(
                r.body(),
                &mut scratch,
                r.row_view().chess960(),
                None,
                |item| {
                    if let AnnotatedProjection::Physical { event, .. } = item {
                        let op = match event {
                            ProjectionEvent::Start { board, .. } => {
                                start = Some(*board);
                                None
                            }
                            ProjectionEvent::Move { word, .. } => Some(TreeOp::Move(word.word())),
                            ProjectionEvent::VariationStart { .. } => Some(TreeOp::Enter),
                            ProjectionEvent::VariationEnd { .. } => Some(TreeOp::Leave),
                            _ => None,
                        };
                        if let Some(op) = op {
                            if ops.try_reserve(1).is_err() {
                                failed = true;
                            } else if !failed {
                                ops.push(op);
                            }
                        }
                    }
                },
            )?;
            if failed {
                return Err(source::Error::ResourceLimit);
            }
            records.push(PreparedTree {
                start: start.ok_or(codec::Error::InvalidStart)?,
                ops,
                physical_bytes: r.body().len() as u64,
            });
        }
        Ok(records)
    })
}

fn physical_tree_pass(db: &source5::Source) -> Result<(usize, u64, u64, u64), source::Error> {
    db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = codec::AnnotationScratch::default();
        let mut sink = Sink::new();
        for i in 0..s.len() {
            let r = reader.record_input(i)?;
            sink.mix(i as u64);
            sink.bytes += r.body().len() as u64;
            let start_moves = sink.moves;
            codec::scan_projection_cancelable::<true>(
                r.body(),
                &mut scratch,
                r.row_view().chess960(),
                None,
                |item| {
                    if let AnnotatedProjection::Physical { event, .. } = item {
                        match event {
                            ProjectionEvent::Start { board, .. } => sink.start(board),
                            ProjectionEvent::Move { word, .. } => {
                                TreeOp::Move(word.word()).digest(&mut sink)
                            }
                            ProjectionEvent::VariationStart { .. } => {
                                TreeOp::Enter.digest(&mut sink)
                            }
                            ProjectionEvent::VariationEnd { .. } => TreeOp::Leave.digest(&mut sink),
                            _ => {}
                        }
                    }
                },
            )?;
            sink.mix(sink.moves - start_moves);
        }
        Ok((s.len(), sink.moves, sink.bytes, sink.digest))
    })
}

fn prepared_tree_pass(
    records: &[PreparedTree],
    mode: usize,
) -> Result<(usize, u64, u64, u64), source::Error> {
    let mut sink = Sink::new();
    let mut stack = Vec::new();
    for (i, r) in records.iter().enumerate() {
        sink.mix(i as u64);
        sink.bytes += r.physical_bytes;
        let start_moves = sink.moves;
        sink.start(&r.start);
        let mut board = r.start;
        let mut parent = None;
        stack.clear();
        for (j, &op) in r.ops.iter().enumerate() {
            if mode != 12 {
                match op {
                    TreeOp::Move(word) => {
                        let mv = Move::from_word(word);
                        // Retain the parent only when the next physical tree
                        // operation enters a variation. Annotation tokens
                        // are not part of the prepared stream.
                        parent = if matches!(r.ops.get(j + 1), Some(TreeOp::Enter)) {
                            Some(board)
                        } else {
                            None
                        };
                        if mode == 14 {
                            black_box(
                                MoveEvent::from_validated(&board, mv)
                                    .ok_or(codec::Error::InvalidMove)?,
                            );
                        }
                        board.play_fast(mv).map_err(|_| codec::Error::InvalidMove)?;
                    }
                    TreeOp::Enter => {
                        let before = parent.ok_or(codec::Error::InvalidVariation)?;
                        stack
                            .try_reserve(1)
                            .map_err(|_| source::Error::ResourceLimit)?;
                        stack.push((board, parent));
                        board = before;
                        parent = None;
                    }
                    TreeOp::Leave => {
                        (board, parent) = stack.pop().ok_or(codec::Error::InvalidVariation)?;
                    }
                }
            }
            op.digest(&mut sink);
        }
        assert!(stack.is_empty());
        black_box(board);
        sink.mix(sink.moves - start_moves);
    }
    Ok((records.len(), sink.moves, sink.bytes, sink.digest))
}

// Independent alternate engine via documented public API only.
// No external implementation copied or inspected. This comparison uses
// the standard-chess corpus and prepared canonical tree operations, not
// a replacement SCID decoder or a complete ChessDB contract claim.
fn alternate_move(word: u16) -> Option<cozy_chess::Move> {
    let mv = Move::from_word(word);
    if mv.is_null() {
        None
    } else {
        Some(cozy_chess::Move {
            from: cozy_chess::Square::index(mv.from().0 as usize),
            to: cozy_chess::Square::index(mv.to().0 as usize),
            promotion: mv.promotion().map(|r| cozy_chess::Piece::index(r as usize)),
        })
    }
}

fn alternate_play(board: &mut cozy_chess::Board, word: u16) -> Result<(), source::Error> {
    if let Some(mv) = alternate_move(word) {
        board.try_play(mv).map_err(|_| codec::Error::InvalidMove)?;
    } else {
        *board = board.null_move().ok_or(codec::Error::InvalidMove)?;
    }
    Ok(())
}

fn alternate_starts(trees: &[PreparedTree]) -> Result<Vec<cozy_chess::Board>, source::Error> {
    trees
        .iter()
        .map(|r| {
            assert!(!r.start.is_chess960(), "standard diagnostic only");
            r.start
                .to_fen()
                .parse()
                .map_err(|_| codec::Error::InvalidStart.into())
        })
        .collect()
}

fn alternate_pass(
    trees: &[PreparedTree],
    starts: &[cozy_chess::Board],
) -> Result<(usize, u64, u64, u64), source::Error> {
    let mut sink = Sink::new();
    let mut stack = Vec::new();
    for (i, (r, start)) in trees.iter().zip(starts).enumerate() {
        sink.mix(i as u64);
        sink.bytes += r.physical_bytes;
        let start_moves = sink.moves;
        sink.start(&r.start);
        let mut board = start.clone();
        let mut parent = None;
        stack.clear();
        for (j, &op) in r.ops.iter().enumerate() {
            match op {
                TreeOp::Move(word) => {
                    parent = if matches!(r.ops.get(j + 1), Some(TreeOp::Enter)) {
                        Some(board.clone())
                    } else {
                        None
                    };
                    alternate_play(&mut board, word)?;
                }
                TreeOp::Enter => {
                    let before = parent.clone().ok_or(codec::Error::InvalidVariation)?;
                    stack
                        .try_reserve(1)
                        .map_err(|_| source::Error::ResourceLimit)?;
                    stack.push((board, parent));
                    board = before;
                    parent = None;
                }
                TreeOp::Leave => {
                    (board, parent) = stack.pop().ok_or(codec::Error::InvalidVariation)?;
                }
            }
            op.digest(&mut sink);
        }
        assert!(stack.is_empty());
        black_box(board);
        sink.mix(sink.moves - start_moves);
    }
    Ok((trees.len(), sink.moves, sink.bytes, sink.digest))
}

// Untimed correctness comparison. Check placement, turn and castling
// at every state. Raw EP/clock representation differences are counted
// explicitly; this is not a complete effective-EP equivalence claim.
fn alternate_parity(
    trees: &[PreparedTree],
    starts: &[cozy_chess::Board],
) -> Result<(u64, u64, u64), source::Error> {
    let mut checked = 0u64;
    let mut ep_different = 0u64;
    let mut clock_different = 0u64;
    let mut stack = Vec::new();
    let mut compare = |a: &Board, b: &cozy_chess::Board| {
        let f = a.to_fen();
        let g = b.to_string();
        let mut x = f.split_whitespace();
        let mut y = g.split_whitespace();
        for _ in 0..3 {
            assert_eq!(x.next(), y.next(), "position state mismatch: {f} / {g}");
        }
        ep_different += u64::from(x.next() != y.next());
        clock_different += u64::from(!x.eq(y));
        checked += 1;
    };
    for (r, start) in trees.iter().zip(starts) {
        let mut a = r.start;
        let mut b = start.clone();
        let mut parent = None;
        stack.clear();
        compare(&a, &b);
        for (j, &op) in r.ops.iter().enumerate() {
            match op {
                TreeOp::Move(word) => {
                    parent = if matches!(r.ops.get(j + 1), Some(TreeOp::Enter)) {
                        Some((a, b.clone()))
                    } else {
                        None
                    };
                    a.play_fast(Move::from_word(word))
                        .map_err(|_| codec::Error::InvalidMove)?;
                    alternate_play(&mut b, word)?;
                }
                TreeOp::Enter => {
                    let before = parent.clone().ok_or(codec::Error::InvalidVariation)?;
                    stack.push((a, b, parent));
                    (a, b) = before;
                    parent = None;
                }
                TreeOp::Leave => {
                    (a, b, parent) = stack.pop().ok_or(codec::Error::InvalidVariation)?;
                }
            }
            compare(&a, &b);
        }
        assert!(stack.is_empty());
    }
    Ok((checked, ep_different, clock_different))
}

fn run(
    db: &source5::Source,
    records: &[Prepared],
    trees: &[PreparedTree],
    alternate: &[cozy_chess::Board],
    mode: usize,
) -> Result<(usize, u64, u64, u64), source::Error> {
    match mode {
        0..=6 => pass(db, mode),
        7..=10 => prepared_pass(records, mode),
        11 => physical_tree_pass(db),
        12..=14 => prepared_tree_pass(trees, mode),
        15 => alternate_pass(trees, alternate),
        _ => unreachable!(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let pairs: usize = args
        .next()
        .ok_or("pairs")?
        .to_str()
        .ok_or("pairs")?
        .parse()?;
    assert!(pairs > 0);
    let t = Instant::now();
    let db = source5::Source::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    let open_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let records = prepare(&db)?;
    let prepare_ns = t.elapsed().as_nanos();
    let prepared_capacity_bytes = records.capacity() * std::mem::size_of::<Prepared>()
        + records
            .iter()
            .map(|r| r.words.capacity() * std::mem::size_of::<u16>())
            .sum::<usize>();
    let t = Instant::now();
    let trees = prepare_tree(&db)?;
    let tree_prepare_ns = t.elapsed().as_nanos();
    let tree_capacity_bytes = trees.capacity() * std::mem::size_of::<PreparedTree>()
        + trees
            .iter()
            .map(|r| r.ops.capacity() * std::mem::size_of::<TreeOp>())
            .sum::<usize>();
    let t = Instant::now();
    let alternate = alternate_starts(&trees)?;
    let alternate_prepare_ns = t.elapsed().as_nanos();
    let alternate_capacity_bytes = alternate.capacity() * std::mem::size_of::<cozy_chess::Board>();
    let (alternate_checked_states, alternate_raw_ep_differences, alternate_clock_differences) =
        alternate_parity(&trees, &alternate)?;
    let mut expected = [None; 5];
    for (mode, &(_, group)) in MODES.iter().enumerate() {
        let result = run(&db, &records, &trees, &alternate, mode)?;
        if let Some(prev) = expected[group] {
            assert_eq!(prev, result, "warmup group {group}");
        } else {
            expected[group] = Some(result);
        }
    }
    print!(
        "{{\"status\":\"first-party-stage-diagnostic\",\"cache\":\"one open session; warmed filesystem; prepared mainlines and trees retained; no device-cold claim\",\"open_ns\":{open_ns},\"prepare_ns\":{prepare_ns},\"prepared_capacity_bytes\":{prepared_capacity_bytes},\"tree_prepare_ns\":{tree_prepare_ns},\"tree_capacity_bytes\":{tree_capacity_bytes},\"alternate_prepare_ns\":{alternate_prepare_ns},\"alternate_capacity_bytes\":{alternate_capacity_bytes},\"alternate_checked_states\":{alternate_checked_states},\"alternate_raw_ep_differences\":{alternate_raw_ep_differences},\"alternate_clock_differences\":{alternate_clock_differences},\"samples\":["
    );
    let mut seed = 0x3fd5a621e97b8c41u64;
    let mut first = true;
    for pair in 0..pairs {
        let mut order = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        for j in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(j, (seed % (j as u64 + 1)) as usize);
        }
        for mode in order {
            let (label, group) = MODES[mode];
            let t = Instant::now();
            let result = run(&db, &records, &trees, &alternate, mode)?;
            let ns = t.elapsed().as_nanos();
            assert_eq!(Some(result), expected[group], "{label} fingerprint");
            if !first {
                print!(",");
            }
            first = false;
            print!(
                "{{\"pair\":{pair},\"mode\":\"{label}\",\"sink_group\":{group},\"ns\":{ns},\"records\":{},\"moves\":{},\"bytes\":{},\"digest\":\"{:016x}\"}}",
                result.0, result.1, result.2, result.3
            );
        }
    }
    println!("]}}");
    Ok(())
}
