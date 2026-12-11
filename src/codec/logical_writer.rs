//! Fresh SI4 creation from canonical ChessDB logical records. No PGN,
//! no source index rows, no native summaries copied from another driver.
//! Physical layout and opcode facts adapted from MIT Brett (see provenance).
//! This is strict internal creation, not transactional mutation.
use super::*;
use chessdb::{
    metadata::{CountPrecision, CountUnit, EcoScheme, Fact, PartialDate, ReportedCount, Score},
    record::{Cancel, Error as LogicalError, Game, Line, Start, records::PlayableRecord},
};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{BufWriter, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
type LResult<T> = std::result::Result<T, LogicalError>;
fn invalid(s: &str) -> LogicalError {
    LogicalError::Invalid(s.into())
}
fn io(e: std::io::Error) -> LogicalError {
    LogicalError::Io(e.to_string())
}
fn codec(e: Error) -> LogicalError {
    match e {
        Error::ResourceLimit => LogicalError::ResourceLimit,
        _ => invalid(&e.to_string()),
    }
}
fn unsupported(s: &'static str) -> LogicalError {
    LogicalError::Unsupported(s)
}
fn pack_date(d: PartialDate) -> LResult<u32> {
    if d == PartialDate::default() {
        return Ok(0);
    }
    if !d.valid() || d.year > 2047 {
        return Err(invalid("SCID4 date range"));
    }
    Ok(u32::from(d.year) << 9
        | u32::from(d.month.unwrap_or(0)) << 5
        | u32::from(d.day.unwrap_or(0)))
}
fn pack_rating(elo: Fact<u32>, record: &PlayableRecord, side: usize) -> LResult<(u16, u8)> {
    use chessdb::metadata::{RatingCategory::*, RatingSystem::*};
    let mut stored = match elo {
        Fact::Value(v) => Some((u16::try_from(v).map_err(|_| invalid("SCID4 rating"))?, 0)),
        Fact::Missing | Fact::Unsupported => None,
        Fact::Undecodable => return Err(unsupported("undecodable Elo")),
    };
    if let Some(d) = record
        .attributes
        .additional
        .as_ref()
        .and_then(|a| a.details.as_ref())
    {
        for r in d.ratings[side].facts() {
            match r.value {
                Fact::Value(v) => {
                    let kind = match (r.kind.system, r.kind.category) {
                        (Elo, Unspecified) => 0,
                        (Generic, Unspecified) => 1,
                        (Generic, Rapid) => 2,
                        (Iccf, Unspecified) => 3,
                        (Uscf, Unspecified) => 4,
                        (Dwz, Unspecified) => 5,
                        (Ecf, Unspecified) => 6,
                        _ => return Err(unsupported("SCID4 rating kind")),
                    };
                    let value = u16::try_from(v).map_err(|_| invalid("SCID4 rating"))?;
                    if stored.is_some_and(|s| s != (value, kind)) {
                        return Err(unsupported("multiple ratings per SCID4 player"));
                    }
                    stored = Some((value, kind));
                }
                Fact::Undecodable => return Err(unsupported("undecodable rating")),
                _ => {}
            }
        }
    }
    if let Some((v, k)) = stored {
        if !(1..=4000).contains(&v) {
            return Err(invalid("SCID4 rating bounds"));
        }
        Ok((v, k))
    } else {
        Ok((0, 0))
    }
}
fn count_code(n: usize) -> u16 {
    match n {
        0..=10 => n as u16,
        11..=12 => 10,
        13..=17 => 11,
        18..=24 => 12,
        25..=34 => 13,
        35..=44 => 14,
        _ => 15,
    }
}
fn material(b: &Board) -> u32 {
    let side = |c| {
        let n = |r| b.piece_bb(c, r).count_ones();
        n(Role::Pawn).min(15)
            | n(Role::Knight).min(3) << 4
            | n(Role::Bishop).min(3) << 6
            | n(Role::Rook).min(3) << 8
            | n(Role::Queen).min(3) << 10
    };
    side(Color::White) << 12 | side(Color::Black)
}
fn home_mask(b: &Board) -> u16 {
    let w = ((b.piece_bb(Color::White, Role::Pawn) >> 8) & 255) as u8;
    let k = ((b.piece_bb(Color::Black, Role::Pawn) >> 48) & 255) as u8;
    u16::from(w.reverse_bits()) << 8 | u16::from(k.reverse_bits())
}
#[derive(Default)]
struct Summary {
    flags: u32,
    comments: usize,
    nags: usize,
    variations: usize,
    home: [u8; 9],
    final_material: u32,
}
/// Format-specific approval, not a general ChessDB conversion interface.
/// Each category is independently opt-in; other unsupported facts remain errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LossPolicy {
    pub source_evidence: bool,
    pub reported_count: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ExportReport {
    pub records: u64,
    pub source_evidence_records: u64,
    pub reported_count_records: u64,
}
fn account_losses(
    record: &PlayableRecord,
    policy: LossPolicy,
    report: &mut ExportReport,
) -> LResult<()> {
    let a = &record.attributes;
    let extra = a.additional.as_deref();
    // SI4 stores the score but cannot encode how it was awarded.
    // Neither source-evidence nor count-loss approval authorizes this loss.
    if extra.is_some_and(|m| matches!(m.award_method, Fact::Value(_) | Fact::Undecodable)) {
        return Err(unsupported("SCID4 award method"));
    }
    if extra
        .and_then(|m| m.details.as_ref())
        .is_some_and(|d| !d.undecodable_text.is_empty())
    {
        // Loss of source evidence is not approval to erase undecodable semantic text.
        return Err(unsupported("SCID4 undecodable text"));
    }
    let evidence = a.provenance.is_some()
        || extra
            .and_then(|m| m.details.as_ref())
            .is_some_and(|d| !d.provenance.is_empty());
    let generated_count = ReportedCount {
        value: record.game.header.mainline_plies & 1023,
        unit: CountUnit::Plies,
        precision: CountPrecision::Modulo(std::num::NonZeroU32::new(1024).unwrap()),
    };
    let counts = extra.is_some_and(|m| {
        !matches!(m.count(CountUnit::Plies), Fact::Unsupported)
            && m.count(CountUnit::Plies) != Fact::Value(generated_count)
            || !matches!(m.count(CountUnit::FullMoves), Fact::Unsupported)
    });
    if evidence && !policy.source_evidence {
        return Err(unsupported(
            "SCID4 source evidence requires explicit approval",
        ));
    }
    if counts && !policy.reported_count {
        return Err(unsupported(
            "SCID4 reported count change requires explicit approval",
        ));
    }
    report.source_evidence_records += u64::from(evidence);
    report.reported_count_records += u64::from(counts);
    Ok(())
}
#[derive(Default)]
struct EncodeScratch {
    record: Vec<u8>,
    comments: Vec<u8>,
    summary: Summary,
}
impl EncodeScratch {
    // Include the pending annotation tail and the final end marker.
    // Reject before growing buffers beyond the native body limit.
    fn reserve_record_bytes(&self, additional: usize) -> LResult<()> {
        if self
            .record
            .len()
            .saturating_add(self.comments.len())
            .saturating_add(additional)
            .saturating_add(1)
            >= 1 << 17
        {
            return Err(LogicalError::ResourceLimit);
        }
        Ok(())
    }
    fn comment(&mut self, comments: &[String]) -> LResult<()> {
        if comments.len() > 1 {
            return Err(unsupported("multiple comments at one SCID attachment"));
        }
        if let Some(text) = comments.first() {
            if text.is_empty() || text.as_bytes().contains(&0) {
                return Err(invalid("SCID4 empty or NUL comment"));
            }
            if self
                .record
                .len()
                .saturating_add(self.comments.len())
                .saturating_add(text.len() + 2)
                >= 1 << 17
            {
                return Err(LogicalError::ResourceLimit);
            }
            self.record.push(12);
            self.comments.extend_from_slice(text.as_bytes());
            self.comments.push(0);
            self.summary.comments += 1;
        }
        Ok(())
    }
    fn line(
        &mut self,
        line: &Line,
        mut board: Board,
        mut lists: PieceLists,
        depth: usize,
        cancel: &Cancel,
    ) -> LResult<()> {
        if depth > 128 {
            return Err(LogicalError::ResourceLimit);
        }
        self.comment(&line.initial_comments)?;
        let mut home = 0xffff;
        for node in &line.moves {
            cancel.check()?;
            if !node.annotation.before.is_empty() {
                return Err(unsupported(
                    "before-move comments outside SCID branch initial",
                ));
            }
            let mv = Move::from_word(node.word);
            let facts = MoveEvent::from_validated(&board, mv)
                .ok_or_else(|| invalid("invalid moves2 word"))?;
            let before = board;
            let before_lists = lists;
            // Board.play performs legality checks, without regenerating the
            // entire legal move list for every word.
            board.play(mv).map_err(|_| invalid("illegal move"))?;
            encode_word(&lists, facts, &mut self.record).map_err(codec)?;
            lists.apply(facts).map_err(codec)?;
            if depth == 0 {
                if let Some(p) = mv.promotion() {
                    self.summary.flags |= 2;
                    if p != Role::Queen {
                        self.summary.flags |= 4;
                    }
                }
                if self.summary.flags & 1 == 0 {
                    let next = home_mask(&board);
                    let change = home & !next;
                    if next & !home != 0 || change.count_ones() > 1 {
                        return Err(invalid("home-pawn signature"));
                    }
                    if change != 0 {
                        let n = self.summary.home[0] as usize;
                        if n >= 16 {
                            return Err(invalid("home-pawn count"));
                        }
                        let value = change.trailing_zeros() as u8;
                        self.summary.home[1 + n / 2] |= if n.is_multiple_of(2) {
                            value << 4
                        } else {
                            value
                        };
                        self.summary.home[0] += 1;
                        home = next;
                    }
                }
            }
            if !node.annotation.nags.is_empty() {
                self.reserve_record_bytes(node.annotation.nags.len().saturating_mul(2))?;
            }
            for (ordinal, &nag) in node.annotation.nags.iter().enumerate() {
                if ordinal & 63 == 0 {
                    cancel.check()?;
                }
                if !(1..=255).contains(&nag) {
                    return Err(unsupported("SCID4 NAG bounds"));
                }
                self.record.extend([11, nag as u8]);
                self.summary.nags += 1;
            }
            self.comment(&node.annotation.after)?;
            for alt in &node.alternatives {
                if alt.moves.is_empty() {
                    return Err(invalid("empty variation"));
                }
                self.record.push(13);
                self.summary.variations += 1;
                self.line(alt, before, before_lists, depth + 1, cancel)?;
                self.record.push(14);
            }
            if self.record.len().saturating_add(self.comments.len()) >= 1 << 17 {
                return Err(LogicalError::ResourceLimit);
            }
        }
        if depth == 0 {
            self.summary.final_material = material(&board);
        }
        Ok(())
    }
    fn tag(&mut self, key: &str, value: &str) -> LResult<()> {
        if key.is_empty()
            || key.len() > 240
            || value.len() > 255
            || key.as_bytes().contains(&0)
            || value.as_bytes().contains(&0)
        {
            return Err(invalid("SCID4 tag bounds"));
        }
        if !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(invalid("SCID4 tag name"));
        }
        self.reserve_record_bytes(key.len() + value.len() + 2)?;
        self.record.push(key.len() as u8);
        self.record.extend_from_slice(key.as_bytes());
        self.record.push(value.len() as u8);
        self.record.extend_from_slice(value.as_bytes());
        Ok(())
    }
    fn prepare(&mut self, record: &PlayableRecord, cancel: &Cancel) -> LResult<Entry> {
        self.prepare_with_policy(
            record,
            cancel,
            LossPolicy::default(),
            &mut ExportReport::default(),
        )
    }
    fn prepare_with_policy(
        &mut self,
        record: &PlayableRecord,
        cancel: &Cancel,
        policy: LossPolicy,
        report: &mut ExportReport,
    ) -> LResult<Entry> {
        let game = &record.game;
        let a = &record.attributes;
        let h = &game.header;
        a.validate_playable(game)?;
        if a.kind != chessdb::query::RecordKind::Game || a.chess960 {
            return Err(unsupported("SCID4 record kind or variant"));
        }
        if a.names
            .iter()
            .any(|n| n.last.is_some() || n.first.is_some())
            || a.author.is_some()
            || a.round.is_some()
            || a.subround.is_some()
            || matches!(a.time_controls, Fact::Value(_) | Fact::Undecodable)
        {
            return Err(unsupported("SCID4 supplemental record attributes"));
        }
        account_losses(record, policy, report)?;
        if h.mainline_plies as usize != game.line.moves.len() {
            return Err(invalid("mainline ply count mismatch"));
        }
        let date = pack_date(h.date)?;
        let event_date = match a.additional.as_ref().map(|m| m.event_date) {
            Some(Fact::Value(d)) => pack_date(d)?,
            Some(Fact::Undecodable) => return Err(unsupported("undecodable event date")),
            _ => 0,
        };
        let packed_event_date = if event_date == 0 {
            // Official SI4 emits a zero absolute event date as a relative
            // year when the game year is 0..=3. Both represent absence;
            // reproduce the canonical writer encoding exactly.
            let year = date >> 9;
            if year <= 3 {
                ((4 - year) << 9) as u16
            } else {
                0
            }
        } else {
            let year = (date >> 9) as i32;
            let event = (event_date >> 9) as i32;
            if year == 0 || !(1..=7).contains(&(event + 4 - year)) {
                return Err(unsupported("SCID4 relative event-date range"));
            }
            (((event + 4 - year) as u32) << 9 | (event_date & 511)) as u16
        };
        let eco = match a.effective_eco(h) {
            Fact::Missing => 0,
            Fact::Value(v) if v.code < 500 => {
                let sub = match v.extension {
                    None => 0,
                    Some(e) if e.scheme == EcoScheme::Scid && e.valid() => u16::from(e.subdivision),
                    _ => return Err(unsupported("non-SCID ECO subdivision")),
                };
                v.code * 131 + sub + 1
            }
            _ => return Err(unsupported("SCID4 ECO fact")),
        };
        if let Some(text) = &h.eco {
            let expected = if eco == 0 {
                String::new()
            } else {
                let base = (eco - 1) / 131;
                let sub = (eco - 1) % 131;
                let mut v = format!("{}{:02}", char::from(b'A' + (base / 100) as u8), base % 100);
                if sub > 0 {
                    let n = sub - 1;
                    v.push(char::from(b'a' + (n / 5) as u8));
                    if n % 5 != 0 {
                        v.push(char::from(b'0' + (n % 5) as u8));
                    }
                }
                v
            };
            if *text != expected {
                return Err(unsupported("conflicting or noncanonical ECO text"));
            }
        }
        let result = match h.result {
            Fact::Missing => 0,
            Fact::Value(Score::WhiteWin) => 1,
            Fact::Value(Score::BlackWin) => 2,
            Fact::Value(Score::Draw) => 3,
            _ => return Err(unsupported("SCID4 score distinction")),
        };
        let (white_elo, white_rating_type) = pack_rating(h.white_elo, record, 0)?;
        let (black_elo, black_rating_type) = pack_rating(h.black_elo, record, 1)?;
        self.record.clear();
        self.comments.clear();
        self.summary = Summary::default();
        let board = game.start.board()?;
        if board.is_chess960() {
            return Err(unsupported("SCID4 Chess960"));
        }
        let custom = !matches!(game.start, Start::Standard);
        if custom {
            self.summary.flags |= 1;
        }
        let mut legacy_text = [None, None];
        for (k, v) in &h.tags {
            cancel.check()?;
            if [
                "White",
                "Black",
                "Event",
                "Site",
                "Round",
                "Date",
                "Result",
                "ECO",
                "WhiteElo",
                "BlackElo",
                "EventDate",
                "FEN",
                "SetUp",
                "Setup",
                "PlyCount",
                "ScidFlags",
                "Variant",
                "WhiteRatingType",
                "BlackRatingType",
                "WhiteUSCF",
                "BlackUSCF",
            ]
            .iter()
            .any(|key| k.eq_ignore_ascii_case(key))
            {
                return Err(unsupported("reserved or conflicting logical header tag"));
            }
            let slot = if k.eq_ignore_ascii_case("Annotator") {
                Some(0)
            } else if k.eq_ignore_ascii_case("Source") {
                Some(1)
            } else {
                None
            };
            if let Some(i) = slot {
                if legacy_text[i].replace(v.as_str()).is_some()
                    || [a.annotator.as_ref(), a.source.as_ref()][i].is_some()
                {
                    return Err(invalid("duplicate supplemental tag"));
                }
            } else {
                self.tag(k, v)?;
            }
        }
        for (i, (key, typed)) in [
            ("Annotator", a.annotator.as_deref()),
            ("Source", a.source.as_deref()),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(v) = typed.or(legacy_text[i]).filter(|v| !v.is_empty()) {
                self.tag(key, v)?;
            }
        }
        self.reserve_record_bytes(2)?;
        self.record.push(0);
        let flags_at = self.record.len();
        self.record.push(0);
        if custom {
            let fen = board.to_fen();
            self.reserve_record_bytes(fen.len() + 1)?;
            self.record.extend_from_slice(fen.as_bytes());
            self.record.push(0);
        }
        let lists = if custom {
            PieceLists::from_board(&board).map_err(codec)?
        } else {
            PieceLists::standard()
        };
        self.line(&game.line, board, lists, 0, cancel)?;
        self.record[flags_at] = self.summary.flags as u8;
        self.record.push(15);
        self.record.extend_from_slice(&self.comments);
        if self.record.len() >= 1 << 17 {
            return Err(LogicalError::ResourceLimit);
        }
        Ok(Entry {
            offset: 0,
            length: self.record.len() as u32,
            flags: self.summary.flags,
            var_counts: u16::from(result) << 12
                | count_code(self.summary.nags) << 8
                | count_code(self.summary.comments) << 4
                | count_code(self.summary.variations),
            white: 0,
            black: 0,
            event: 0,
            site: 0,
            round: 0,
            date,
            event_date,
            packed_event_date,
            result,
            eco,
            white_elo,
            black_elo,
            white_rating_type,
            black_rating_type,
            reported_plies: (h.mainline_plies & 1023) as u16,
            final_material: self.summary.final_material,
            stored_line: 0,
            home_pawn_data: self.summary.home,
        })
    }
}
#[derive(Default)]
struct NameBuilder {
    names: Names,
    ids: [BTreeMap<String, u32>; 4],
    frequencies: [Vec<u32>; 4],
}
impl NameBuilder {
    fn intern(&mut self, kind: usize, value: Option<&str>) -> LResult<u32> {
        let value = value.unwrap_or("?");
        if value.is_empty() || value.len() > 255 || value.as_bytes().contains(&0) {
            return Err(invalid("SCID4 name bounds"));
        }
        if let Some(&id) = self.ids[kind].get(value) {
            let freq = &mut self.frequencies[kind][id as usize];
            *freq = freq
                .checked_add(1)
                .filter(|v| *v <= 0xffffff)
                .ok_or(LogicalError::ResourceLimit)?;
            return Ok(id);
        }
        let table = &mut self.names.tables[kind];
        let id = table.spans.len() as u32;
        if id + 1 >= [1 << 20, 1 << 19, 1 << 19, 1 << 18][kind] {
            return Err(LogicalError::ResourceLimit);
        }
        let offset = u32::try_from(table.arena.len()).map_err(|_| LogicalError::ResourceLimit)?;
        table
            .arena
            .try_reserve(value.len())
            .map_err(|_| LogicalError::ResourceLimit)?;
        table
            .spans
            .try_reserve(1)
            .map_err(|_| LogicalError::ResourceLimit)?;
        self.frequencies[kind]
            .try_reserve(1)
            .map_err(|_| LogicalError::ResourceLimit)?;
        table.arena.extend_from_slice(value.as_bytes());
        table.spans.push(Some((offset, value.len() as u8)));
        self.frequencies[kind].push(1);
        self.ids[kind].insert(value.to_owned(), id);
        Ok(id)
    }
    fn assign(&mut self, e: &mut Entry, game: &Game) -> LResult<()> {
        let h = &game.header;
        e.white = self.intern(0, h.white.name.as_deref())?;
        e.black = self.intern(0, h.black.name.as_deref())?;
        e.event = self.intern(1, h.event.name.as_deref())?;
        e.site = self.intern(2, h.site.name.as_deref())?;
        e.round = self.intern(3, h.round.as_deref())?;
        Ok(())
    }
}
struct DirGuard {
    path: PathBuf,
    keep: bool,
}
impl Drop for DirGuard {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
static NEXT: AtomicU64 = AtomicU64::new(0);
/// Export a new family inside a new directory. The target directory must
/// not exist. Stage and sync all members before installing them. Ordinary
/// failures/cancellation clean owned staging; no multi-file crash atomicity.
pub(crate) fn create4<R: std::borrow::Borrow<PlayableRecord>>(
    dest: &Path,
    records: impl IntoIterator<Item = LResult<R>>,
    cancel: &Cancel,
) -> LResult<u64> {
    Ok(create4_with_policy(dest, records, cancel, LossPolicy::default())?.records)
}
pub(crate) fn create4_with_policy<R: std::borrow::Borrow<PlayableRecord>>(
    dest: &Path,
    records: impl IntoIterator<Item = LResult<R>>,
    cancel: &Cancel,
    policy: LossPolicy,
) -> LResult<ExportReport> {
    create4_impl(dest, records, cancel, policy, |_, _| Ok(()))
}
/// Fault boundaries are internal and compile away for ordinary creation.
/// Tests inject real ErrorKind::StorageFull / interruption at specific
/// stages without filling or damaging the user's filesystem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Stage,
    Record,
    IndexSync,
    BodySync,
    NameSync,
    Verify,
    ReserveDestination,
    Link(usize),
}
fn create4_impl<R: std::borrow::Borrow<PlayableRecord>>(
    dest: &Path,
    records: impl IntoIterator<Item = LResult<R>>,
    cancel: &Cancel,
    policy: LossPolicy,
    mut fault: impl FnMut(Phase, &Path) -> LResult<()>,
) -> LResult<ExportReport> {
    if dest.exists() {
        return Err(LogicalError::Conflict);
    }
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stage = loop {
        let p = parent.join(format!(
            ".scidvault-stage-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&p) {
            Ok(()) => break p,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io(e)),
        }
    };
    let _stage = DirGuard {
        path: stage.clone(),
        keep: false,
    };
    fault(Phase::Stage, &stage)?;
    let mut index = BufWriter::new(File::create_new(stage.join("database.si4")).map_err(io)?);
    let mut body = BufWriter::new(File::create_new(stage.join("database.sg4")).map_err(io)?);
    let mut header = [0u8; 182];
    header[..8].copy_from_slice(b"Scid.si\0");
    header[8..10].copy_from_slice(&400u16.to_be_bytes());
    index.write_all(&header).map_err(io)?;
    let mut names = NameBuilder::default();
    let mut scratch = EncodeScratch::default();
    let mut offset = 0u64;
    let mut count = 0u32;
    let mut report = ExportReport::default();
    for record in records {
        cancel.check()?;
        let item = record?;
        let record = item.borrow();
        if count >= 0xfffffe {
            return Err(LogicalError::ResourceLimit);
        }
        let mut e = scratch.prepare_with_policy(record, cancel, policy, &mut report)?;
        names.assign(&mut e, &record.game)?;
        let room = (1u64 << 17) - (offset % (1u64 << 17));
        if room < u64::from(e.length) {
            // The format requires whole records within 128 KiB blocks.
            // Zero padding is ignored by indexed readers.
            const ZERO: [u8; 8192] = [0; 8192];
            let mut left = room;
            while left > 0 {
                let n = left.min(ZERO.len() as u64) as usize;
                body.write_all(&ZERO[..n]).map_err(io)?;
                left -= n as u64;
            }
            offset += room;
        }
        if offset + u64::from(e.length) >= 1u64 << 32 {
            return Err(LogicalError::ResourceLimit);
        }
        e.offset = offset;
        let row = encode_index4(e).map_err(codec)?;
        fault(Phase::Record, &stage)?;
        body.write_all(&scratch.record).map_err(io)?;
        index.write_all(&row).map_err(io)?;
        offset += u64::from(e.length);
        count += 1;
    }
    index.seek(SeekFrom::Start(14)).map_err(io)?;
    index.write_all(&count.to_be_bytes()[1..]).map_err(io)?;
    index.flush().map_err(io)?;
    fault(Phase::IndexSync, &stage)?;
    index.get_ref().sync_all().map_err(io)?;
    body.flush().map_err(io)?;
    fault(Phase::BodySync, &stage)?;
    body.get_ref().sync_all().map_err(io)?;
    drop(index);
    drop(body);
    let mut out = Vec::new();
    encode_names4(&names.names, &names.frequencies, &mut out).map_err(codec)?;
    let mut name = File::create_new(stage.join("database.sn4")).map_err(io)?;
    name.write_all(&out).map_err(io)?;
    fault(Phase::NameSync, &stage)?;
    name.sync_all().map_err(io)?;
    drop(name);
    fault(Phase::Verify, &stage)?;
    // Cheap staged structural verification: independently read back actual
    // companions, check sizes, exact rows, locations and all name IDs.
    // Full logical interoperability is a separate independent CI gate.
    verify_staged(&stage, count, offset, &names.names, &out, cancel)?;
    cancel.check()?;
    fault(Phase::ReserveDestination, dest)?;
    // Reserve destination without replacing any pre-existing directory.
    fs::create_dir(dest).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            LogicalError::Conflict
        } else {
            io(e)
        }
    })?;
    let mut installed = Vec::with_capacity(3);
    for (i, suffix) in ["sg4", "sn4", "si4"].into_iter().enumerate() {
        let f = format!("database.{suffix}");
        let target = dest.join(&f);
        let result = (|| -> LResult<()> {
            cancel.check()?;
            fault(Phase::Link(i), dest)?;
            fs::hard_link(stage.join(&f), &target).map_err(io)
        })();
        if let Err(e) = result {
            for path in installed {
                let _ = fs::remove_file(path);
            }
            // Never recursively remove a destination; a concurrent
            // creator may have added unrelated content.
            let _ = fs::remove_dir(dest);
            return Err(e);
        }
        installed.push(target);
    }
    report.records = u64::from(count);
    Ok(report)
}

fn verify_staged(
    stage: &Path,
    count: u32,
    body_len: u64,
    names: &Names,
    name_bytes: &[u8],
    cancel: &Cancel,
) -> LResult<()> {
    use std::io::{BufReader, Read};
    let index = File::open(stage.join("database.si4")).map_err(io)?;
    let game = File::open(stage.join("database.sg4")).map_err(io)?;
    let name = File::open(stage.join("database.sn4")).map_err(io)?;
    if index.metadata().map_err(io)?.len() != 182 + 47 * u64::from(count)
        || game.metadata().map_err(io)?.len() != body_len
        || name.metadata().map_err(io)?.len() != name_bytes.len() as u64
    {
        return Err(LogicalError::Corrupt("staged file length".into()));
    }
    let mut reader = BufReader::new(index);
    let mut header = [0u8; 182];
    reader.read_exact(&mut header).map_err(io)?;
    if &header[..8] != b"Scid.si\0"
        || be_u16(&header[8..10]) != 400
        || be_u24(&header[14..17]) != count
    {
        return Err(LogicalError::Corrupt("staged index header".into()));
    }
    let mut last_end = 0;
    for _ in 0..count {
        cancel.check()?;
        let mut row = [0u8; 47];
        reader.read_exact(&mut row).map_err(io)?;
        let h = IndexRecord {
            bytes: &row,
            version: 400,
        };
        let (offset, len) = h.location();
        let end = offset
            .checked_add(u64::from(len))
            .ok_or_else(|| LogicalError::Corrupt("staged location".into()))?;
        if len == 0 || offset < last_end || end > body_len || offset / 131072 != (end - 1) / 131072
        {
            return Err(LogicalError::Corrupt("staged record location".into()));
        }
        for (kind, id) in [0, 0, 1, 2, 3].into_iter().zip(h.name_ids()) {
            if names.get(kind, id).is_none() {
                return Err(LogicalError::Corrupt("staged name ID".into()));
            }
        }
        last_end = end;
    }
    if last_end != body_len {
        return Err(LogicalError::Corrupt("staged trailing body".into()));
    }
    let mut reader = BufReader::new(name);
    let mut buffer = [0u8; 8192];
    for expected in name_bytes.chunks(buffer.len()) {
        cancel.check()?;
        reader
            .read_exact(&mut buffer[..expected.len()])
            .map_err(io)?;
        if &buffer[..expected.len()] != expected {
            return Err(LogicalError::Corrupt("staged name bytes".into()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::{
        GameId,
        record::{Annotation, Entity, Header, Node, records::RecordAttributes},
    };
    fn sample() -> PlayableRecord {
        let game = Game {
            header: Header {
                id: GameId(1),
                white: Entity {
                    id: None,
                    name: Some("Alpha".into()),
                },
                black: Entity {
                    id: None,
                    name: Some("Beta".into()),
                },
                event: Entity::default(),
                site: Entity::default(),
                date: PartialDate {
                    year: 2024,
                    month: Some(2),
                    day: Some(29),
                },
                white_elo: Fact::Value(2400),
                black_elo: Fact::Missing,
                result: Fact::Missing,
                eco: Some("B20".into()),
                round: None,
                tags: BTreeMap::new(),
                mainline_plies: 1,
            },
            start: Start::Standard,
            line: Line {
                initial_comments: vec!["root".into()],
                moves: vec![Node {
                    word: Move::quiet(Square::new(12), Square::new(28)).word(),
                    annotation: Annotation {
                        before: vec![],
                        after: vec!["after".into()],
                        nags: vec![1],
                    },
                    alternatives: vec![],
                }],
            },
        };
        PlayableRecord {
            attributes: RecordAttributes::authored(&game).unwrap(),
            game,
        }
    }
    #[test]
    fn staged_failures_and_cancellation_preserve_destination() {
        let root = std::env::temp_dir().join(format!(
            "scidvault-fault-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let _root = DirGuard {
            path: root.clone(),
            keep: false,
        };
        let dest = root.join("new");
        let sample = sample();
        let cancel = Cancel::default();
        for phase in [
            Phase::Stage,
            Phase::Record,
            Phase::IndexSync,
            Phase::BodySync,
            Phase::NameSync,
            Phase::Verify,
            Phase::ReserveDestination,
            Phase::Link(0),
            Phase::Link(1),
            Phase::Link(2),
        ] {
            let error = create4_impl(
                &dest,
                [Ok(&sample)],
                &cancel,
                LossPolicy::default(),
                |at, _| {
                    if at == phase {
                        return Err(io(std::io::ErrorKind::StorageFull.into()));
                    }
                    Ok(())
                },
            )
            .unwrap_err();
            assert!(matches!(error, LogicalError::Io(_)));
            assert!(!dest.exists(), "{phase:?}");
            assert_eq!(fs::read_dir(&root).unwrap().count(), 0, "{phase:?}");
        }
        let cancellation = Cancel::default();
        assert!(matches!(
            create4_impl(
                &dest,
                [Ok(&sample)],
                &cancellation,
                LossPolicy::default(),
                |phase, _| {
                    if phase == Phase::Link(1) {
                        cancellation.cancel();
                    }
                    Ok(())
                }
            ),
            Err(LogicalError::Cancelled)
        ));
        assert!(!dest.exists());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        let result = create4_impl(
            &dest,
            [Ok(&sample)],
            &cancel,
            LossPolicy::default(),
            |phase, path| {
                if phase == Phase::ReserveDestination {
                    fs::create_dir(path).map_err(io)?;
                    fs::write(path.join("keep"), b"original").map_err(io)?;
                }
                Ok(())
            },
        );
        assert!(matches!(result, Err(LogicalError::Conflict)));
        assert_eq!(fs::read(dest.join("keep")).unwrap(), b"original");
        assert_eq!(fs::read_dir(&dest).unwrap().count(), 1);
        fs::remove_dir_all(&dest).unwrap();
        let error = create4_impl(
            &dest,
            [Ok(&sample)],
            &cancel,
            LossPolicy::default(),
            |phase, path| {
                if phase == Phase::Verify {
                    let f = File::options()
                        .write(true)
                        .open(path.join("database.sg4"))
                        .map_err(io)?;
                    f.set_len(0).map_err(io)?;
                }
                Ok(())
            },
        )
        .unwrap_err();
        assert!(matches!(error, LogicalError::Corrupt(_)));
        assert!(!dest.exists());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    }
    #[test]
    fn oversized_tag_and_nag_inventories_fail_before_buffer_growth() {
        let mut scratch = EncodeScratch::default();
        let cancel = Cancel::default();
        let mut r = sample();
        for i in 0..1000 {
            r.game
                .header
                .tags
                .insert(format!("Tag{i}"), "x".repeat(250));
        }
        assert!(matches!(
            scratch.prepare(&r, &cancel),
            Err(LogicalError::ResourceLimit)
        ));
        assert!(scratch.record.len() < 1 << 17);
        r.game.header.tags.clear();
        r.game.line.moves[0].annotation.nags = vec![1; 70000];
        assert!(matches!(
            scratch.prepare(&r, &cancel),
            Err(LogicalError::ResourceLimit)
        ));
        assert!(scratch.record.len() < 1024);
        r.game.line.moves[0].annotation.nags = vec![1];
        assert!(scratch.prepare(&r, &cancel).is_ok());
    }
    #[test]
    fn logical_body_and_index_are_derived() {
        let r = sample();
        let mut scratch = EncodeScratch::default();
        let e = scratch.prepare(&r, &Cancel::default()).unwrap();
        assert_eq!(e.reported_plies, 1);
        assert_eq!(e.home_pawn_data[0], 1);
        assert_eq!(e.home_pawn_data[1], 0xb0);
        assert_eq!(e.final_material, material(&Board::startpos()));
        let mut m = 0;
        let mut c = 0;
        scan_annotated(
            &scratch.record,
            &mut AnnotationScratch::default(),
            |event| match event {
                AnnotatedEvent::Physical {
                    event: Event::Move { .. },
                    ..
                } => m += 1,
                AnnotatedEvent::Comment { .. } => c += 1,
                _ => {}
            },
        )
        .unwrap();
        assert_eq!((m, c), (1, 2));
    }
    #[test]
    fn source_count_and_provenance_losses_are_separate() {
        use chessdb::metadata::{AdditionalMetadata, SourceProvenance};
        let mut record = sample();
        let mut m = AdditionalMetadata::default();
        m.counts[0] = Fact::Value(ReportedCount {
            value: 1,
            unit: CountUnit::Plies,
            precision: CountPrecision::Modulo(std::num::NonZeroU32::new(1024).unwrap()),
        });
        record.attributes.additional = Some(Box::new(m));
        let mut report = ExportReport::default();
        let mut scratch = EncodeScratch::default();
        assert!(scratch.prepare(&record, &Cancel::default()).is_ok());
        record.attributes.provenance =
            Some(SourceProvenance::new("example.native", "index", 1, None, b"raw").unwrap());
        assert!(scratch.prepare(&record, &Cancel::default()).is_err());
        let approve = LossPolicy {
            source_evidence: true,
            reported_count: false,
        };
        scratch
            .prepare_with_policy(&record, &Cancel::default(), approve, &mut report)
            .unwrap();
        assert_eq!(report.source_evidence_records, 1);
        assert_eq!(report.reported_count_records, 0);
        record.attributes.additional.as_mut().unwrap().counts[0] = Fact::Value(ReportedCount {
            value: 1,
            unit: CountUnit::Plies,
            precision: CountPrecision::Exact,
        });
        assert!(
            scratch
                .prepare_with_policy(&record, &Cancel::default(), approve, &mut report)
                .is_err()
        );
        let both = LossPolicy {
            source_evidence: true,
            reported_count: true,
        };
        scratch
            .prepare_with_policy(&record, &Cancel::default(), both, &mut report)
            .unwrap();
        assert_eq!(report.reported_count_records, 1);
        record
            .attributes
            .additional
            .as_mut()
            .unwrap()
            .details_mut()
            .undecodable_text
            .push(chessdb::metadata::TextField::White);
        assert!(
            scratch
                .prepare_with_policy(&record, &Cancel::default(), both, &mut report)
                .is_err()
        );
    }
    #[test]
    fn writer_rejects_unrepresentable_award_and_rating_facts() {
        use chessdb::metadata::{AdditionalMetadata, AwardMethod};
        let cancel = Cancel::default();
        let mut scratch = EncodeScratch::default();
        let mut record = sample();
        record.game.header.result = Fact::Value(Score::WhiteWin);
        for award_method in [Fact::Value(AwardMethod::Forfeit), Fact::Undecodable] {
            record.attributes.additional = Some(Box::new(AdditionalMetadata {
                award_method,
                ..Default::default()
            }));
            assert!(matches!(
                scratch.prepare_with_policy(
                    &record,
                    &cancel,
                    LossPolicy {
                        source_evidence: true,
                        reported_count: true
                    },
                    &mut ExportReport::default()
                ),
                Err(LogicalError::Unsupported("SCID4 award method"))
            ));
        }
        record.attributes.additional = None;
        for rating in [4001, 65536, u32::MAX] {
            record.game.header.white_elo = Fact::Value(rating);
            assert!(scratch.prepare(&record, &cancel).is_err());
        }
        record.game.header.white_elo = Fact::Undecodable;
        assert!(scratch.prepare(&record, &cancel).is_err());
        record.game.header.white_elo = Fact::Value(4000);
        assert!(scratch.prepare(&record, &cancel).is_ok());
    }
    #[test]
    fn staged_writer_refuses_collisions_and_loss() {
        let dest = std::env::temp_dir().join(format!(
            "scidvault-writer-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let r = sample();
        assert_eq!(create4(&dest, [Ok(&r)], &Cancel::default()).unwrap(), 1);
        let idx = fs::read(dest.join("database.si4")).unwrap();
        assert_eq!(Index::parse(&idx).unwrap().len(), 1);
        assert!(matches!(
            create4(&dest, [Ok(&r)], &Cancel::default()),
            Err(LogicalError::Conflict)
        ));
        fs::remove_dir_all(&dest).unwrap();
        let mut loss = r.clone();
        loss.game.header.result = Fact::Value(Score::BothLost);
        assert!(create4(&dest, [Ok(&r), Ok(&loss)], &Cancel::default()).is_err());
        assert!(!dest.exists());
        let cancel = Cancel::default();
        cancel.cancel();
        assert!(matches!(
            create4(&dest, [Ok(&r)], &cancel),
            Err(LogicalError::Cancelled)
        ));
        assert!(!dest.exists());
    }
}
