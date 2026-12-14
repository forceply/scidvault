//! Native SI5 file-backed read foundation, internal until common-contract
//! integration. Reuses immutable companion stamps and positional I/O.
use crate::{
    codec::{self, si5},
    source::{BodyWindow, Error, Member},
};
use std::path::Path;

type Result<T> = std::result::Result<T, Error>;
const MAX_BODY: usize = (1 << 17) - 1;

/// Resource bounds for opening SI5 index, namebase, span directory and record bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub index_bytes: usize,
    pub raw_name_bytes: usize,
    pub name_spans: usize,
    pub span_bytes: usize,
    pub body_bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            index_bytes: 512 << 20,
            raw_name_bytes: 256 << 20,
            name_spans: 10_000_000,
            span_bytes: 256 << 20,
            body_bytes: MAX_BODY,
        }
    }
}
impl Limits {
    /// Explicit large-corpus diagnostic policy; not a default resource
    /// promise. All three retained directories remain separately bounded.
    pub fn capacity() -> Self {
        Self {
            index_bytes: 1 << 30,
            raw_name_bytes: 1 << 30,
            name_spans: 32_000_000,
            span_bytes: 1 << 30,
            body_bytes: MAX_BODY,
        }
    }
}
fn physical_error(e: si5::Error) -> Error {
    match e {
        si5::Error::Limit => Error::ResourceLimit,
        si5::Error::Cancelled => codec::Error::Cancelled.into(),
        si5::Error::Name => codec::Error::InvalidName.into(),
        si5::Error::Index | si5::Error::Range => codec::Error::InvalidIndex.into(),
    }
}
fn check_stop<F: Fn() -> bool + ?Sized>(stop: Option<&F>) -> Result<()> {
    if stop.is_some_and(|stop| stop()) {
        Err(codec::Error::Cancelled.into())
    } else {
        Ok(())
    }
}
pub(crate) struct Source {
    index: Member,
    name: Member,
    game: Member,
    index_bytes: Vec<u8>,
    names: si5::OwnedNames,
    limits: Limits,
    encoding: codec::TextEncoding,
}
impl Source {
    pub fn open(
        path: &Path,
        limits: Limits,
        encoding: codec::TextEncoding,
        stop: Option<&dyn Fn() -> bool>,
    ) -> Result<Self> {
        check_stop(stop)?;
        if !path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case("si5"))
        {
            return Err(Error::UnsupportedFamily);
        }
        let mut index = Member::open(path.to_owned())?;
        let mut name = Member::open(path.with_extension("sn5"))?;
        let game = Member::open(path.with_extension("sg5"))?;
        let index_bytes = index.read_all_cancelable(limits.index_bytes, stop)?;
        si5::Index::parse(&index_bytes).map_err(physical_error)?;
        check_stop(stop)?;
        let raw_names = name.read_all_cancelable(limits.raw_name_bytes, stop)?;
        check_stop(stop)?;
        let names = si5::OwnedNames::parse(raw_names, limits.name_spans, limits.span_bytes, stop)
            .map_err(physical_error)?;
        check_stop(stop)?;
        let result = Self {
            index,
            name,
            game,
            index_bytes,
            names,
            limits,
            encoding,
        };
        result.check()?;
        Ok(result)
    }
    fn check(&self) -> Result<()> {
        self.index.check()?;
        self.name.check()?;
        self.game.check()
    }
    /// Borrow a stable directory for the whole read scope. Caller must
    /// prevent external mutation; stamp checks are not transactional locks.
    pub fn read<T>(
        &self,
        stop: Option<&(dyn Fn() -> bool + Sync)>,
        f: impl FnOnce(&Session<'_>) -> Result<T>,
    ) -> Result<T> {
        self.check()?;
        check_stop(stop)?;
        let result = {
            let session = Session {
                index: si5::Index::parse(&self.index_bytes).map_err(physical_error)?,
                names: self.names.view(),
                game: &self.game,
                body_limit: self.limits.body_bytes.min(MAX_BODY),
                encoding: self.encoding,
                stop,
            };
            f(&session)
        };
        self.check()?;
        check_stop(stop)?;
        result
    }
}

pub(crate) struct Session<'a> {
    index: si5::Index<'a>,
    names: si5::Names<'a>,
    game: &'a Member,
    body_limit: usize,
    encoding: codec::TextEncoding,
    stop: Option<&'a (dyn Fn() -> bool + Sync)>,
}
#[derive(Default)]
pub(crate) struct Scratch {
    body: Vec<u8>,
    annotation: codec::AnnotationScratch,
}
/// Reusable explicitly mainline-only projection. This is not a complete
/// logical Game: raw tags, annotations and alternative lines are validated
/// physically but not materialized or decoded as text. No stale-cache
/// board escapes from the projection; only the fully initialized start.
#[derive(Default)]
pub(crate) struct MainlineScratch {
    decoder: codec::AnnotationScratch,
    words: Vec<u16>,
}
pub(crate) struct MainlineView<'s> {
    pub start: gigachess::Board,
    pub words: &'s [u16],
}
/// Validated and provisional inputs are distinct internal types. Only a
/// successful full annotated traversal can produce a validated record.
pub(crate) type Record<'a, 's> = RecordInput<'a, 's, true>;
pub(crate) struct RecordInput<'a, 's, const VALIDATED: bool> {
    row: si5::RowView<'a>,
    names: [&'a [u8]; 5],
    body: &'s [u8],
    encoding: codec::TextEncoding,
}
impl<'a, 's, const VALIDATED: bool> RecordInput<'a, 's, VALIDATED> {
    pub fn row(&self) -> si5::Row {
        self.row.decode()
    }
    pub fn row_view(&self) -> si5::RowView<'a> {
        self.row
    }
    pub fn names(&self) -> [&'a [u8]; 5] {
        self.names
    }
    pub fn body(&self) -> &'s [u8] {
        self.body
    }
    pub fn encoding(&self) -> codec::TextEncoding {
        self.encoding
    }

    pub fn mainline<'m>(
        &self,
        scratch: &'m mut MainlineScratch,
        stop: Option<&dyn Fn() -> bool>,
    ) -> Result<MainlineView<'m>> {
        check_stop(stop)?;
        scratch.words.clear();
        let hint = usize::from(self.row.reported_plies()).min(self.body.len());
        scratch
            .words
            .try_reserve(hint)
            .map_err(|_| Error::ResourceLimit)?;
        let mut start = None;
        let mut failure = None;
        // This consumer retains only the start board and moves2 words.
        // Keep full physical/annotation validation but do not construct unused
        // MoveEvent facts (including captured-piece identity).
        codec::scan_owned_projection::<true>(
            self.body,
            &mut scratch.decoder,
            self.row.chess960(),
            stop,
            |item| {
                if failure.is_some() {
                    return;
                }
                if let codec::AnnotatedProjection::Physical { event, .. } = item {
                    match event {
                        codec::ProjectionEvent::Start { board, .. } => start = Some(*board),
                        codec::ProjectionEvent::Move { word, depth: 0, .. } => {
                            if scratch.words.try_reserve(1).is_err() {
                                failure = Some(Error::ResourceLimit);
                            } else {
                                scratch.words.push(word.word());
                            }
                        }
                        _ => {}
                    }
                }
            },
        )?;
        if let Some(error) = failure {
            return Err(error);
        }
        check_stop(stop)?;
        Ok(MainlineView {
            start: start.ok_or(codec::Error::InvalidStart)?,
            words: &scratch.words,
        })
    }

    pub fn scan(
        &self,
        scratch: &mut codec::AnnotationScratch,
        stop: Option<&dyn Fn() -> bool>,
        visit: impl for<'b, 'c> FnMut(codec::AnnotatedEvent<'b, 'c>),
    ) -> Result<()> {
        codec::scan_annotated_variant_cancelable::<true>(
            self.body,
            scratch,
            self.row.chess960(),
            stop,
            visit,
        )?;
        Ok(())
    }
}
impl<'a> Session<'a> {
    pub fn len(&self) -> usize {
        self.index.len()
    }
    pub fn row(&self, id: usize) -> Option<si5::RowView<'a>> {
        self.index.view(id)
    }
    pub fn names(&self) -> &si5::Names<'a> {
        &self.names
    }
    pub fn encoding(&self) -> codec::TextEncoding {
        self.encoding
    }
    /// Internal physical bytes for a consumer that validates its own replay.
    /// The borrowed slice must never be exposed as a validated record.
    pub fn record_bytes<'s>(&self, id: usize, scratch: &'s mut Scratch) -> Result<&'s [u8]> {
        check_stop(self.stop)?;
        let row = self.row(id).ok_or(codec::Error::InvalidIndex)?;
        let range = row.body_range(self.game.len()).map_err(physical_error)?;
        self.game
            .read_bounded_at(range, self.body_limit, &mut scratch.body)?;
        check_stop(self.stop)?;
        Ok(&scratch.body)
    }
    /// Shared legacy window, with SI5's own checked block-range and body
    /// budget. Lazy callers need not read a byte until metadata matches.
    pub fn sequential(&self, window_bytes: usize) -> Result<Sequential<'_, 'a>> {
        Ok(Sequential {
            session: self,
            window: BodyWindow::new(self.game, window_bytes)?,
        })
    }
    /// Provisional bytes for a consumer performing complete validation in
    /// its own traversal. It must discard all provisional output on error.
    pub fn record_input<'s>(
        &self,
        id: usize,
        scratch: &'s mut Scratch,
    ) -> Result<RecordInput<'a, 's, false>> {
        check_stop(self.stop)?;
        let row = self.row(id).ok_or(codec::Error::InvalidIndex)?;
        let mut names = [&[][..]; 5];
        for (out, (kind, native_id)) in names
            .iter_mut()
            .zip([0, 0, 1, 2, 3].into_iter().zip(row.ids()))
        {
            *out = self
                .names
                .get(kind, native_id)
                .ok_or(codec::Error::InvalidName)?;
        }
        let body = self.record_bytes(id, scratch)?;
        Ok(RecordInput {
            row,
            names,
            body,
            encoding: self.encoding,
        })
    }
    /// Full structural validation before returning a record. Cancellation or
    /// malformed annotations cannot leak a partial successful record.
    pub fn record<'s>(
        &self,
        id: usize,
        scratch: &'s mut Scratch,
        stop: Option<&dyn Fn() -> bool>,
    ) -> Result<Record<'a, 's>> {
        let scope_stop = self.stop;
        let combined = || scope_stop.is_some_and(|f| f()) || stop.is_some_and(|f| f());
        let stop: Option<&dyn Fn() -> bool> = if scope_stop.is_some() || stop.is_some() {
            Some(&combined)
        } else {
            None
        };
        check_stop(stop)?;
        let view = self.row(id).ok_or(codec::Error::InvalidIndex)?;
        let row = view.decode();
        let mut names = [&[][..]; 5];
        for (out, (kind, native_id)) in names
            .iter_mut()
            .zip([0, 0, 1, 2, 3].into_iter().zip(row.ids))
        {
            *out = self
                .names
                .get(kind, native_id)
                .ok_or(codec::Error::InvalidName)?;
        }
        let range = row.body_range(self.game.len()).map_err(physical_error)?;
        self.game
            .read_bounded_at(range, self.body_limit, &mut scratch.body)?;
        codec::scan_annotated_variant_cancelable::<true>(
            &scratch.body,
            &mut scratch.annotation,
            row.chess960,
            stop,
            |_| {},
        )?;
        check_stop(stop)?;
        Ok(RecordInput {
            row: view,
            names,
            body: &scratch.body,
            encoding: self.encoding,
        })
    }
}

pub(crate) struct Sequential<'s, 'a> {
    session: &'s Session<'a>,
    window: BodyWindow<'a>,
}
impl<'a> Sequential<'_, 'a> {
    pub fn record_bytes(&mut self, id: usize) -> Result<&[u8]> {
        check_stop(self.session.stop)?;
        let row = self.session.row(id).ok_or(codec::Error::InvalidIndex)?;
        let range = row
            .body_range(self.session.game.len())
            .map_err(physical_error)?;
        let len = (range.end - range.start) as usize;
        if len > self.session.body_limit {
            return Err(Error::ResourceLimit);
        }
        let body = self.window.record_bytes(range.start, len)?;
        check_stop(self.session.stop)?;
        Ok(body)
    }
    pub fn record_input(&mut self, id: usize) -> Result<RecordInput<'a, '_, false>> {
        let row = self.session.row(id).ok_or(codec::Error::InvalidIndex)?;
        let encoding = self.session.encoding;
        let mut names = [&[][..]; 5];
        for (out, (kind, native_id)) in names
            .iter_mut()
            .zip([0, 0, 1, 2, 3].into_iter().zip(row.ids()))
        {
            *out = self
                .session
                .names
                .get(kind, native_id)
                .ok_or(codec::Error::InvalidName)?;
        }
        let body = self.record_bytes(id)?;
        Ok(RecordInput {
            row,
            names,
            body,
            encoding,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };
    #[test]
    fn sequential_matches_positional_on_independent_geometry() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let db = Source::open(&path, Limits::default(), codec::TextEncoding::Utf8, None).unwrap();
        db.read(None, |s| {
            let mut reader = s.sequential(128 << 10)?;
            let mut raw = Scratch::default();
            for i in (0..s.len()).chain((0..s.len()).rev()) {
                let input = reader.record_input(i)?;
                let expected = s.record(i, &mut raw, None)?;
                assert_eq!(input.body(), expected.body());
                assert_eq!(input.names(), expected.names());
                assert_eq!(input.row_view().bytes(), expected.row_view().bytes());
            }
            assert!(reader.record_bytes(s.len()).is_err());
            assert!(s.sequential(1).is_err());
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn demand_specialization_preserves_native_events_and_live_board_state() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let db = Source::open(&path, Limits::default(), codec::TextEncoding::Utf8, None).unwrap();
        db.read(None, |s| {
            let mut raw = Scratch::default();
            let mut full = codec::AnnotationScratch::default();
            let mut fast = codec::AnnotationScratch::default();
            for i in 0..s.len() {
                let r = s.record_input(i, &mut raw)?;
                fn describe(e: codec::AnnotatedProjection<'_, '_>) -> String {
                    use codec::{AnnotatedProjection, ProjectionEvent};
                    match e {
                        AnnotatedProjection::Physical { target, event } => {
                            let value = match event {
                                ProjectionEvent::Start { flags, board } => {
                                    format!("S {flags} {}", board.to_fen())
                                }
                                ProjectionEvent::Move {
                                    word,
                                    ply,
                                    depth,
                                    facts,
                                } => format!("M {word} {ply} {depth} {facts:?}"),
                                ProjectionEvent::VariationStart { ply } => format!("V {ply}"),
                                ProjectionEvent::VariationEnd { ply } => format!("E {ply}"),
                                ProjectionEvent::CommentBytes { bytes, ply } => {
                                    format!("B {bytes:?} {ply}")
                                }
                                other => format!("{other:?}"),
                            };
                            format!("{} {value}", target.0)
                        }
                        AnnotatedProjection::Comment { target, bytes } => {
                            format!("C {} {bytes:?}", target.0)
                        }
                    }
                }
                let mut a = Vec::new();
                let mut b = Vec::new();
                r.scan(&mut full, None, |e| a.push(describe(e.into())))?;
                codec::scan_projection_cancelable::<true>(
                    r.body(),
                    &mut fast,
                    r.row_view().chess960(),
                    None,
                    |e| b.push(describe(e)),
                )?;
                assert_eq!(a, b, "native record {i}");
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn word_only_mainline_matches_factful_projection() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let db = open(&path, Limits::default()).unwrap();
        db.read(None, |s| {
            let mut reader = s.sequential(128 << 10)?;
            let mut reference = codec::AnnotationScratch::default();
            let mut candidate = MainlineScratch::default();
            let mut words = Vec::new();
            for i in (0..s.len()).chain((0..s.len()).rev()) {
                let record = reader.record_input(i)?;
                let mut start = None;
                words.clear();
                codec::scan_projection_cancelable::<true>(
                    record.body(),
                    &mut reference,
                    record.row_view().chess960(),
                    None,
                    |item| {
                        if let codec::AnnotatedProjection::Physical { event, .. } = item {
                            match event {
                                codec::ProjectionEvent::Start { board, .. } => start = Some(*board),
                                codec::ProjectionEvent::Move { word, depth: 0, .. } => {
                                    words.push(word.word());
                                }
                                _ => {}
                            }
                        }
                    },
                )?;
                let result = record.mainline(&mut candidate, None)?;
                assert_eq!(Some(result.start), start, "start {i}");
                assert_eq!(result.words, words.as_slice(), "moves {i}");
            }
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn mainline_projection_fails_closed_on_malformed_suffix() {
        let temp = Temp::new();
        let path = temp.fixture();
        let mut row = si5::Row {
            length: 4,
            ..Default::default()
        };
        let mut scratch = MainlineScratch::default();
        for body in [
            &[0, 0, 0xcf, 15][..],
            &[0, 0, 0xcf, 13][..],
            &[0, 0, 0xcf, 12, 15][..],
            &[0, 0, 15][..],
        ] {
            row.length = body.len() as u32;
            fs::write(&path, row.encode().unwrap()).unwrap();
            fs::write(path.with_extension("sg5"), body).unwrap();
            let db = open(&path, Limits::default()).unwrap();
            db.read(None, |s| {
                let mut raw = Scratch::default();
                let record = s.record_input(0, &mut raw)?;
                let result = record.mainline(&mut scratch, None);
                match body {
                    [0, 0, 0xcf, 15] => assert_eq!(result.unwrap().words.len(), 1),
                    [0, 0, 15] => assert!(result.unwrap().words.is_empty()),
                    _ => assert!(result.is_err()),
                }
                Ok(())
            })
            .unwrap();
        }
    }
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "scidvault-si5-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&p).unwrap();
            Self(p)
        }
        fn fixture(&self) -> PathBuf {
            let path = self.0.join("fixture.si5");
            let row = si5::Row {
                length: 3,
                ..Default::default()
            };
            fs::write(&path, row.encode().unwrap()).unwrap();
            fs::write(path.with_extension("sn5"), b"\x08P\x09E\x0aS\x0bR").unwrap();
            fs::write(path.with_extension("sg5"), [0, 0, 15]).unwrap();
            path
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn open(p: &Path, limits: Limits) -> Result<Source> {
        Source::open(p, limits, codec::TextEncoding::Utf8, None)
    }
    #[test]
    fn scoped_record_and_cancellation() {
        let temp = Temp::new();
        let p = temp.fixture();
        let db = open(&p, Limits::default()).unwrap();
        let mut scratch = Scratch::default();
        assert!(matches!(
            db.read(Some(&|| true), |_| Ok(())),
            Err(Error::Codec(codec::Error::Cancelled))
        ));
        db.read(None, |s| {
            assert_eq!(s.len(), 1);
            assert!(matches!(
                s.record(1, &mut scratch, None),
                Err(Error::Codec(codec::Error::InvalidIndex))
            ));
            assert!(matches!(
                s.record(0, &mut scratch, Some(&|| true)),
                Err(Error::Codec(codec::Error::Cancelled))
            ));
            let r = s.record(0, &mut scratch, None)?;
            assert_eq!(r.names, [b"P", b"P", b"E", b"S", b"R"]);
            assert_eq!(r.body, [0, 0, 15]);
            Ok(())
        })
        .unwrap();
        fs::write(p.with_extension("sg5"), [0, 0, 15, 0]).unwrap();
        assert!(matches!(db.read(None, |_| Ok(())), Err(Error::Changed)));
    }
    #[test]
    fn active_open_cancellation_and_retry() {
        let temp = Temp::new();
        let p = temp.fixture();
        let raw = b"\x08P\x09E\x0aS\x0bR".repeat(140_000);
        fs::write(p.with_extension("sn5"), raw).unwrap();
        let checks = AtomicUsize::new(0);
        let stop = || checks.fetch_add(1, Ordering::Relaxed) >= 12;
        assert!(matches!(
            Source::open(
                &p,
                Limits::default(),
                codec::TextEncoding::Utf8,
                Some(&stop)
            ),
            Err(Error::Codec(codec::Error::Cancelled))
        ));
        let db = open(&p, Limits::default()).unwrap();
        let stop = AtomicUsize::new(0);
        let cancellation = || stop.fetch_add(1, Ordering::Relaxed) >= 2;
        assert!(matches!(
            db.read(Some(&cancellation), |s| s
                .record(0, &mut Scratch::default(), None)
                .map(|_| ())),
            Err(Error::Codec(codec::Error::Cancelled))
        ));
        db.read(None, |s| {
            assert_eq!(
                s.record(0, &mut Scratch::default(), None)?.body(),
                [0, 0, 15]
            );
            Ok(())
        })
        .unwrap();
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn full_source_reads_actual_sparse_high_offset() {
        use std::io::{Seek, SeekFrom, Write};
        let temp = Temp::new();
        let p = temp.fixture();
        let offset = (1u64 << 32) + 131072;
        let row = si5::Row {
            offset,
            length: 3,
            ..Default::default()
        };
        fs::write(&p, row.encode().unwrap()).unwrap();
        let mut game = fs::File::create(p.with_extension("sg5")).unwrap();
        game.seek(SeekFrom::Start(offset)).unwrap();
        game.write_all(&[0, 0, 15]).unwrap();
        drop(game);
        let db = open(&p, Limits::default()).unwrap();
        db.read(None, |s| {
            let mut scratch = Scratch::default();
            let record = s.record(0, &mut scratch, None)?;
            assert_eq!(record.row().offset, offset);
            assert_eq!(record.body(), [0, 0, 15]);
            Ok(())
        })
        .unwrap();
    }
    #[test]
    fn preserved_producer_native_interchange() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let before = ["si5", "sn5", "sg5"].map(|ext| fs::read(path.with_extension(ext)).unwrap());
        let db = open(&path, Limits::default()).unwrap();
        let mut scratch = Scratch::default();
        let mut annotations = codec::AnnotationScratch::default();
        let (mut starts, mut moves, mut comments, mut nags) = (0, 0, 0, 0);
        db.read(None, |s| {
            assert_eq!(s.len(), 112);
            for id in 0..s.len() {
                let record = s.record(id, &mut scratch, None)?;
                record.scan(&mut annotations, None, |event| match event {
                    codec::AnnotatedEvent::Physical { event, .. } => match event {
                        codec::Event::Start { board, .. } => {
                            assert!(board.is_chess960());
                            starts += 1;
                        }
                        codec::Event::Move { .. } => moves += 1,
                        codec::Event::Nag(_) => nags += 1,
                        _ => {}
                    },
                    codec::AnnotatedEvent::Comment { .. } => comments += 1,
                })?;
            }
            Ok(())
        })
        .unwrap();
        assert_eq!((starts, moves, comments, nags), (112, 336, 336, 112));
        let after = ["si5", "sn5", "sg5"].map(|ext| fs::read(path.with_extension(ext)).unwrap());
        assert_eq!(before, after);
    }

    #[test]
    fn concurrent_immutable_scopes_use_independent_scratch() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let db = open(&path, Limits::default()).unwrap();
        std::thread::scope(|scope| {
            let handles = (0..4)
                .map(|worker| {
                    let db = &db;
                    scope.spawn(move || {
                        let mut scratch = Scratch::default();
                        db.read(None, |s| {
                            let mut count = 0;
                            for i in (worker..s.len()).step_by(4) {
                                let r = s.record(i, &mut scratch, None)?;
                                assert_eq!(r.row(), s.row(i).unwrap().decode());
                                count += 1;
                            }
                            Ok(count)
                        })
                        .unwrap()
                    })
                })
                .collect::<Vec<_>>();
            assert_eq!(
                handles
                    .into_iter()
                    .map(|h| h.join().unwrap())
                    .sum::<usize>(),
                112
            );
        });
    }

    #[test]
    fn malformed_record_scratch_reuse_and_scope_change() {
        let temp = Temp::new();
        let p = temp.fixture();
        let first = si5::Row {
            length: 5,
            ..Default::default()
        }
        .encode()
        .unwrap();
        let second = si5::Row {
            offset: 5,
            length: 3,
            ..Default::default()
        }
        .encode()
        .unwrap();
        fs::write(&p, [first, second].concat()).unwrap();
        fs::write(p.with_extension("sg5"), [0, 0, 207, 12, 15, 0, 0, 15]).unwrap();
        let db = open(&p, Limits::default()).unwrap();
        let mut scratch = Scratch::default();
        db.read(None, |s| {
            assert!(matches!(
                s.record(0, &mut scratch, None),
                Err(Error::Codec(codec::Error::InvalidAnnotation))
            ));
            assert_eq!(s.record(1, &mut scratch, None)?.body(), [0, 0, 15]);
            Ok(())
        })
        .unwrap();
        assert!(matches!(
            db.read(None, |_| {
                fs::write(p.with_extension("sn5"), b"\x08P").unwrap();
                Ok(())
            }),
            Err(Error::Changed)
        ));
    }

    #[test]
    fn malformed_and_budget_errors_do_not_return_records() {
        let temp = Temp::new();
        let p = temp.fixture();
        assert!(matches!(
            open(
                &p,
                Limits {
                    index_bytes: 55,
                    ..Default::default()
                }
            ),
            Err(Error::ResourceLimit)
        ));
        let db = open(
            &p,
            Limits {
                body_bytes: 2,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(matches!(
            db.read(None, |s| s
                .record(0, &mut Scratch::default(), None)
                .map(|_| ())),
            Err(Error::ResourceLimit)
        ));
        fs::write(p.with_extension("sg5"), [0, 0, 0]).unwrap();
        let db = open(&p, Limits::default()).unwrap();
        assert!(matches!(
            db.read(None, |s| s
                .record(0, &mut Scratch::default(), None)
                .map(|_| ())),
            Err(Error::Codec(_))
        ));
        fs::write(p.with_extension("sn5"), [0x80]).unwrap();
        assert!(matches!(
            open(&p, Limits::default()),
            Err(Error::Codec(codec::Error::InvalidName))
        ));
    }
}
