//! Internal, bounded, read-only file source for native SI3/SI4 families.
//! The caller must prevent mutation of every companion for the entire scope.
//! Metadata checks detect common changes; they are not a transactional snapshot.
use crate::codec::{self, Event, Index, IndexRecord, Names};
use std::{
    fs::{self, File, Metadata},
    io::{self, Read},
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Debug)]
pub(crate) enum Error {
    Io(io::Error),
    Codec(codec::Error),
    Changed,
    ResourceLimit,
    UnsupportedFamily,
}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<codec::Error> for Error {
    fn from(e: codec::Error) -> Self {
        Self::Codec(e)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "SCID source I/O: {e}"),
            Self::Codec(e) => write!(f, "SCID codec: {e}"),
            Self::Changed => write!(f, "SCID source changed during immutable read scope"),
            Self::ResourceLimit => write!(f, "SCID source exceeds configured resource limit"),
            Self::UnsupportedFamily => write!(f, "unsupported or inconsistent SCID file family"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Codec(e) => Some(e),
            _ => None,
        }
    }
}
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy)]
pub(crate) struct Limits {
    pub index_bytes: usize,
    pub name_bytes: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    len: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
    #[cfg(unix)]
    identity: (u64, u64),
}
impl Stamp {
    fn from_metadata(m: &Metadata) -> Result<Self> {
        if !m.is_file() {
            return Err(Error::UnsupportedFamily);
        }
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Ok(Self {
            len: m.len(),
            modified: m.modified().ok(),
            created: m.created().ok(),
            #[cfg(unix)]
            identity: (m.dev(), m.ino()),
        })
    }
}
pub(crate) struct Member {
    path: PathBuf,
    file: File,
    stamp: Stamp,
    #[cfg(windows)]
    positional_read: std::sync::Mutex<()>,
}
impl Member {
    pub(crate) fn open(path: PathBuf) -> Result<Self> {
        let initial = Stamp::from_metadata(&fs::metadata(&path)?)?;
        let file = File::open(&path)?;
        let stamp = Stamp::from_metadata(&file.metadata()?)?;
        if initial != stamp {
            return Err(Error::Changed);
        }
        Ok(Self {
            path,
            file,
            stamp,
            #[cfg(windows)]
            positional_read: std::sync::Mutex::new(()),
        })
    }
    pub(crate) fn check(&self) -> Result<()> {
        if self.stamp != Stamp::from_metadata(&self.file.metadata()?)?
            || self.stamp != Stamp::from_metadata(&fs::metadata(&self.path)?)?
        {
            return Err(Error::Changed);
        }
        Ok(())
    }
    pub(crate) fn len(&self) -> u64 {
        self.stamp.len
    }
    /// Share the same positional I/O contract for all SCID families.
    /// Windows seek_read uses a shared file pointer; serialize only that I/O.
    #[inline]
    fn read_positional(&self, bytes: &mut [u8], offset: u64) -> Result<()> {
        #[cfg(windows)]
        let _guard = self
            .positional_read
            .lock()
            .map_err(|_| Error::Io(io::Error::other("game read lock poisoned")))?;
        read_at(&self.file, bytes, offset)?;
        Ok(())
    }
    /// No allocation proportional to the offset; caller owns scratch.
    pub(crate) fn read_bounded_at(
        &self,
        range: std::ops::Range<u64>,
        max: usize,
        bytes: &mut Vec<u8>,
    ) -> Result<()> {
        let len = range
            .end
            .checked_sub(range.start)
            .ok_or(codec::Error::InvalidIndex)?;
        if range.end > self.len() {
            return Err(codec::Error::InvalidIndex.into());
        }
        let len = usize::try_from(len).map_err(|_| Error::ResourceLimit)?;
        if len > max {
            return Err(Error::ResourceLimit);
        }
        if len > bytes.len() {
            bytes
                .try_reserve_exact(len - bytes.len())
                .map_err(|_| Error::ResourceLimit)?;
        }
        bytes.resize(len, 0);
        self.read_positional(bytes, range.start)
    }
    /// Checked admission with cooperative cancellation between bounded I/O
    /// chunks. Does not expose a partially read member.
    pub(crate) fn read_all_cancelable(
        &mut self,
        max: usize,
        stop: Option<&dyn Fn() -> bool>,
    ) -> Result<Vec<u8>> {
        let Some(stop) = stop else {
            return self.read_all(max);
        };
        if stop() {
            return Err(codec::Error::Cancelled.into());
        }
        let len = usize::try_from(self.stamp.len).map_err(|_| Error::ResourceLimit)?;
        if len > max {
            return Err(Error::ResourceLimit);
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(len)
            .map_err(|_| Error::ResourceLimit)?;
        for start in (0..len).step_by(1 << 20) {
            if stop() {
                return Err(codec::Error::Cancelled.into());
            }
            let end = start.saturating_add(1 << 20).min(len);
            bytes.resize(end, 0);
            self.file.read_exact(&mut bytes[start..end])?;
        }
        self.check()?;
        if stop() {
            return Err(codec::Error::Cancelled.into());
        }
        Ok(bytes)
    }
    pub(crate) fn read_all(&mut self, max: usize) -> Result<Vec<u8>> {
        let len = usize::try_from(self.stamp.len).map_err(|_| Error::ResourceLimit)?;
        if len > max {
            return Err(Error::ResourceLimit);
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(len)
            .map_err(|_| Error::ResourceLimit)?;
        bytes.resize(len, 0);
        self.file.read_exact(&mut bytes)?;
        self.check()?;
        Ok(bytes)
    }
}

pub(crate) struct Source {
    index: Member,
    name: Member,
    game: Member,
    index_bytes: Vec<u8>,
    names: Names,
}
impl Source {
    pub fn open(path: &Path, limits: Limits) -> Result<Self> {
        Self::open_encoded(path, limits, codec::TextEncoding::Utf8)
    }
    pub fn open_encoded(
        path: &Path,
        limits: Limits,
        encoding: codec::TextEncoding,
    ) -> Result<Self> {
        // Explicit family selection avoids accidentally opening an unrelated
        // file or accepting the unqualified SI5 layout.
        let (sn, sg, want_v4) = match path.extension().and_then(|s| s.to_str()) {
            Some(s) if s.eq_ignore_ascii_case("si3") => ("sn3", "sg3", false),
            Some(s) if s.eq_ignore_ascii_case("si4") => ("sn4", "sg4", true),
            _ => return Err(Error::UnsupportedFamily),
        };
        let mut index = Member::open(path.to_path_buf())?;
        let mut name = Member::open(path.with_extension(sn))?;
        let game = Member::open(path.with_extension(sg))?;
        let index_bytes = index.read_all(limits.index_bytes)?;
        let view = Index::parse(&index_bytes)?;
        if (view.version() == 400) != want_v4 {
            return Err(Error::UnsupportedFamily);
        }
        let name_bytes = name.read_all(limits.name_bytes)?;
        // The input buffer and expanded namebase have independent caps.
        // The legacy decoded-name cache shares the retained namebase cap.
        let names = Names::parse_bounded(&name_bytes, limits.name_bytes)?;
        let remaining = limits
            .name_bytes
            .checked_sub(names.retained_bytes())
            .ok_or(Error::ResourceLimit)?;
        let names = names.with_encoding(encoding, remaining)?;
        if names.retained_bytes() > limits.name_bytes {
            return Err(Error::ResourceLimit);
        }
        drop(name_bytes);
        let source = Self {
            index,
            name,
            game,
            index_bytes,
            names,
        };
        source.check()?;
        Ok(source)
    }
    fn check(&self) -> Result<()> {
        self.index.check()?;
        self.name.check()?;
        self.game.check()
    }
    /// Immutable-by-contract scope. Does not promise transactional
    /// consistency against an external writer or same-stamp modifications.
    pub fn read<T>(&self, f: impl FnOnce(&Session<'_>) -> Result<T>) -> Result<T> {
        self.check()?;
        let session = Session {
            source: self,
            index: Index::parse(&self.index_bytes)?,
        };
        let result = f(&session);
        self.check()?;
        result
    }
}
pub(crate) struct Session<'a> {
    source: &'a Source,
    index: Index<'a>,
}
#[derive(Default)]
pub(crate) struct Scratch {
    body: Vec<u8>,
    decoder: codec::Scratch,
}
impl<'a> Session<'a> {
    pub fn len(&self) -> usize {
        self.index.len()
    }
    pub fn index(&self) -> &Index<'_> {
        &self.index
    }
    pub fn header(&self, id: usize) -> Option<IndexRecord<'a>> {
        self.index.view(id)
    }
    pub fn names(&self) -> &'a Names {
        &self.source.names
    }
    fn location(&self, id: usize) -> Result<(u64, usize)> {
        let (offset, length) = self
            .header(id)
            .ok_or(codec::Error::InvalidIndex)?
            .location();
        let end = offset
            .checked_add(u64::from(length))
            .ok_or(codec::Error::InvalidIndex)?;
        if end > self.source.game.stamp.len {
            return Err(codec::Error::InvalidIndex.into());
        }
        Ok((offset, length as usize))
    }
    fn read_game_at(&self, body: &mut [u8], offset: u64) -> Result<()> {
        self.source.game.read_positional(body, offset)
    }
    fn fill(&self, id: usize, body: &mut Vec<u8>) -> Result<()> {
        let (offset, len) = self.location(id)?;
        if len > body.len() {
            body.try_reserve(len - body.len())
                .map_err(|_| Error::ResourceLimit)?;
        }
        body.resize(len, 0);
        self.read_game_at(body, offset)?;
        Ok(())
    }
    pub fn record_bytes<'s>(&self, id: usize, scratch: &'s mut Scratch) -> Result<&'s [u8]> {
        self.fill(id, &mut scratch.body)?;
        Ok(&scratch.body)
    }
    pub fn scan(
        &self,
        id: usize,
        scratch: &mut Scratch,
        visit: impl for<'b, 'c> FnMut(Event<'b, 'c>),
    ) -> Result<()> {
        self.fill(id, &mut scratch.body)?;
        codec::scan(&scratch.body, &mut scratch.decoder, visit)?;
        Ok(())
    }
}
/// Shared bounded window for a single immutable companion. Invalidate
/// before I/O and do not retain beyond the enclosing read scope.
pub(crate) struct BodyWindow<'a> {
    member: &'a Member,
    limit: usize,
    start: Option<u64>,
    bytes: Vec<u8>,
    adaptive: bool,
    last_end: Option<u64>,
    dense: u8,
}
impl<'a> BodyWindow<'a> {
    pub fn new(member: &'a Member, limit: usize) -> Result<Self> {
        if !(128 * 1024..=8 * 1024 * 1024).contains(&limit) {
            return Err(Error::ResourceLimit);
        }
        Ok(Self {
            member,
            limit,
            start: None,
            bytes: Vec::new(),
            adaptive: false,
            last_end: None,
            dense: 0,
        })
    }
    /// Optional SI5 policy: start with a small positional read, grow to
    /// the configured ceiling only when actual selected bodies are close.
    /// Fixed legacy windows and full sequential streams remain unchanged.
    pub fn adaptive(member: &'a Member, limit: usize) -> Result<Self> {
        let mut out = Self::new(member, limit)?;
        out.adaptive = true;
        Ok(out)
    }
    fn range(&mut self, offset: u64, len: usize) -> Result<std::ops::Range<usize>> {
        let end = offset
            .checked_add(len as u64)
            .ok_or(codec::Error::InvalidIndex)?;
        if end > self.member.len() {
            return Err(codec::Error::InvalidIndex.into());
        }
        if len > self.limit {
            return Err(Error::ResourceLimit);
        }
        let read_limit = if self.adaptive {
            if self
                .last_end
                .is_some_and(|last| offset >= last && offset - last <= 4096)
            {
                self.dense = self.dense.saturating_add(1).min(8);
            } else {
                self.dense = 0;
            }
            self.last_end = Some(end);
            // Sparse misses read at most the selected body plus a small
            // forward window. Dense selections recover the fixed ceiling.
            let target = if self.dense >= 4 {
                self.limit
            } else if self.dense >= 2 {
                128 << 10
            } else {
                4096
            };
            target.min(self.limit).max(len)
        } else {
            self.limit
        };
        if let Some(start) = self.start
            && let Some(relative) = offset.checked_sub(start)
            && let Ok(relative) = usize::try_from(relative)
            && let Some(end) = relative.checked_add(len)
            && end <= self.bytes.len()
        {
            return Ok(relative..end);
        }
        self.start = None;
        let n = (self.member.len() - offset).min(read_limit as u64) as usize;
        if n > self.bytes.len() {
            self.bytes
                .try_reserve_exact(n - self.bytes.len())
                .map_err(|_| Error::ResourceLimit)?;
        }
        self.bytes.resize(n, 0);
        self.member.read_positional(&mut self.bytes, offset)?;
        self.start = Some(offset);
        Ok(0..len)
    }
    pub fn record_bytes(&mut self, offset: u64, len: usize) -> Result<&[u8]> {
        let range = self.range(offset, len)?;
        Ok(&self.bytes[range])
    }
}
/// Bounded sequential window, scoped to this immutable read session.
pub(crate) struct Sequential<'s, 'a> {
    session: &'s Session<'a>,
    window: BodyWindow<'a>,
    decoder: codec::Scratch,
}
impl<'a> Session<'a> {
    pub fn sequential(&self, window_bytes: usize) -> Result<Sequential<'_, 'a>> {
        Ok(Sequential {
            session: self,
            window: BodyWindow::new(&self.source.game, window_bytes)?,
            decoder: codec::Scratch::default(),
        })
    }
}
impl Sequential<'_, '_> {
    pub fn record_bytes(&mut self, id: usize) -> Result<&[u8]> {
        let (offset, len) = self.session.location(id)?;
        self.window.record_bytes(offset, len)
    }
    pub fn scan(&mut self, id: usize, visit: impl for<'b, 'c> FnMut(Event<'b, 'c>)) -> Result<()> {
        let (offset, len) = self.session.location(id)?;
        let bytes = self.window.record_bytes(offset, len)?;
        codec::scan(bytes, &mut self.decoder, visit)?;
        Ok(())
    }
}
#[cfg(unix)]
fn read_at(file: &File, bytes: &mut [u8], offset: u64) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    file.read_exact_at(bytes, offset)
}
#[cfg(windows)]
fn read_at(file: &File, mut bytes: &mut [u8], mut offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !bytes.is_empty() {
        match file.seek_read(bytes, offset) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                offset += n as u64;
                bytes = &mut bytes[n..];
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
#[cfg(not(any(unix, windows)))]
fn read_at(_file: &File, _bytes: &mut [u8], _offset: u64) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            loop {
                let path = std::env::temp_dir().join(format!(
                    "scidvault-source-{}-{}",
                    std::process::id(),
                    COUNTER.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{e}"),
                }
            }
        }
        fn fixture(&self) -> PathBuf {
            let path = self.0.join("sample.si4");
            let mut index = vec![0; 182 + 47];
            index[..8].copy_from_slice(b"Scid.si\0");
            index[8..10].copy_from_slice(&400u16.to_be_bytes());
            index[16] = 1;
            index[182 + 4..182 + 6].copy_from_slice(&5u16.to_be_bytes());
            let mut names = vec![0; 36];
            names[..8].copy_from_slice(b"Scid.sn\0");
            fs::write(&path, index).unwrap();
            fs::write(path.with_extension("sn4"), names).unwrap();
            fs::write(path.with_extension("sg4"), [0, 0, 0xcf, 0xcf, 15]).unwrap();
            path
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn limits() -> Limits {
        Limits {
            index_bytes: 1 << 20,
            name_bytes: 1 << 20,
        }
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn si5_sparse_high_offset_bounded_read() {
        use std::io::{Seek, SeekFrom, Write};
        let temp = Temp::new();
        let path = temp.0.join("high.sg5");
        let offset = (1u64 << 32) + 131072;
        let expected = [0, 0, 0xcf, 0xcf, 15];
        {
            let mut file = File::create(&path).unwrap();
            file.seek(SeekFrom::Start(offset)).unwrap();
            file.write_all(&expected).unwrap();
        }
        let row = crate::codec::si5::Row {
            offset,
            length: expected.len() as u32,
            ..Default::default()
        };
        let member = Member::open(path.clone()).unwrap();
        let mut body = Vec::new();
        let range = row.body_range(member.len()).unwrap();
        assert!(matches!(
            member.read_bounded_at(range.clone(), 4, &mut body),
            Err(Error::ResourceLimit)
        ));
        assert!(body.is_empty());
        member.read_bounded_at(range, 131071, &mut body).unwrap();
        assert_eq!(body, expected);
        assert!(body.capacity() <= 131071);
        let mut scratch = codec::AnnotationScratch::default();
        let mut moves = 0;
        codec::scan_annotated_with_variant::<true>(&body, &mut scratch, false, |event| {
            if matches!(
                event,
                codec::AnnotatedEvent::Physical {
                    event: Event::Move { .. },
                    ..
                }
            ) {
                moves += 1;
            }
        })
        .unwrap();
        assert_eq!(moves, 2);
        assert!(matches!(
            member.read_bounded_at(offset..offset + 6, 131071, &mut body),
            Err(Error::Codec(_))
        ));
        member.check().unwrap();
        assert_eq!(
            fs::metadata(path).unwrap().len(),
            offset + expected.len() as u64
        );
    }
    #[test]
    fn file_backed_records_reuse_scratch_and_preserve_source() {
        let tmp = Temp::new();
        let path = tmp.fixture();
        let source = Source::open(&path, limits()).unwrap();
        let mut scratch = Scratch::default();
        source
            .read(|s| {
                assert_eq!(s.len(), 1);
                assert_eq!(s.record_bytes(0, &mut scratch)?, &[0, 0, 0xcf, 0xcf, 15]);
                let cap = scratch.body.capacity();
                let mut plies = 0;
                for _ in 0..100 {
                    s.scan(0, &mut scratch, |event| {
                        if matches!(event, Event::Move { .. }) {
                            plies += 1;
                        }
                    })?;
                    assert_eq!(scratch.body.capacity(), cap);
                }
                assert_eq!(plies, 200);
                assert!(matches!(
                    s.record_bytes(1, &mut scratch),
                    Err(Error::Codec(codec::Error::InvalidIndex))
                ));
                Ok(())
            })
            .unwrap();
        assert_eq!(
            fs::read(path.with_extension("sg4")).unwrap(),
            [0, 0, 0xcf, 0xcf, 15]
        );
    }
    #[test]
    fn sequential_window_handles_boundaries_backwards_and_invalid_offsets() {
        let tmp = Temp::new();
        let path = tmp.fixture();
        let mut index = fs::read(&path).unwrap();
        let row = index[182..].to_vec();
        index[16] = 4;
        for offset in [131_070u32, 262_143, 999_999] {
            let mut next = row.clone();
            next[..4].copy_from_slice(&offset.to_be_bytes());
            index.extend(next);
        }
        fs::write(&path, index).unwrap();
        let mut body = vec![0; 262_148];
        for (offset, move_word) in [(0, 0xcf), (131_070, 0xbf), (262_143, 0xaf)] {
            body[offset..offset + 5].copy_from_slice(&[0, 0, move_word, move_word, 15]);
        }
        fs::write(path.with_extension("sg4"), body).unwrap();
        let source = Source::open(&path, limits()).unwrap();
        source
            .read(|session| {
                assert!(matches!(session.sequential(1), Err(Error::ResourceLimit)));
                let mut sequential = session.sequential(128 * 1024)?;
                let mut direct = Scratch::default();
                for id in [0, 1, 2, 1, 0, 2] {
                    assert_eq!(
                        sequential.record_bytes(id)?,
                        session.record_bytes(id, &mut direct)?
                    );
                }
                assert!(sequential.window.bytes.capacity() <= 128 * 1024);
                assert!(matches!(
                    sequential.record_bytes(3),
                    Err(Error::Codec(codec::Error::InvalidIndex))
                ));
                Ok(())
            })
            .unwrap();
    }
    #[test]
    fn reject_size_limit_and_detect_file_change() {
        let tmp = Temp::new();
        let path = tmp.fixture();
        assert!(matches!(
            Source::open(
                &path,
                Limits {
                    index_bytes: 1,
                    name_bytes: 100
                }
            ),
            Err(Error::ResourceLimit)
        ));
        let source = Source::open(&path, limits()).unwrap();
        fs::write(path.with_extension("sg4"), [0, 0, 15]).unwrap();
        assert!(matches!(source.read(|_| Ok(())), Err(Error::Changed)));
    }
    #[test]
    #[ignore = "requires explicitly supplied local SCID fixture"]
    fn file_backed_native_fixture() {
        let path = PathBuf::from(std::env::var_os("SCIDVAULT_LOCAL_FIXTURE").unwrap());
        let source = Source::open(
            &path,
            Limits {
                index_bytes: 1 << 30,
                name_bytes: 1 << 30,
            },
        )
        .unwrap();
        let mut scratch = Scratch::default();
        source
            .read(|s| {
                let mut moves = 0u64;
                for id in 0..s.len() {
                    let header = s.header(id).unwrap();
                    for (kind, n) in [0, 0, 1, 2, 3].into_iter().zip(header.name_ids()) {
                        assert!(s.names().get(kind, n).is_some());
                    }
                    s.scan(id, &mut scratch, |event| {
                        if matches!(event, Event::Move { .. }) {
                            moves += 1;
                        }
                    })?;
                }
                println!(
                    "file_backed_records={} moves={} reusable_body_capacity={}",
                    s.len(),
                    moves,
                    scratch.body.capacity()
                );
                Ok(())
            })
            .unwrap();
    }
}
