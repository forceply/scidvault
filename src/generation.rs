//! Internal generation dispatch. One format decision per open/session
//! operation; all per-record loops remain statically specialized.
use crate::{codec, driver, driver5, logical_reader, source, source5};
use chessdb::{
    GameId,
    header::{self, HeaderReader},
    lifecycle::{LifecycleRead, RecordIdentity, RecordIdentityInspection, StateSelection},
    metadata::Field,
    profile::SupportedProfile,
    query::{
        self, Cancellation, Capabilities, Eligibility, Page, PageRequest, Query, QueryPages,
        QueryWitnesses, Snapshot, Witness,
    },
    read::{
        Consistency, Database as DatabaseContract, DatabaseDriver, DriverDescriptor, OpeningCount,
        OpeningPreparationLimits, OpeningRows, OpeningStatistics, PreparedOpeningExplorer,
        ReadRecord, RecordBrowse, RecordCatalogue, RecordRead, RecordStream, SearchCount,
        Session as SessionContract, VisitError,
    },
    record::{Cancel, Error},
};
use std::{
    num::NonZeroUsize,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Error>;

/// Supported native SCID physical database families.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Si3,
    Si4,
    Si5,
}
impl Family {
    /// Detect the SCID generation from the index file extension (`.si3`, `.si4`, `.si5`).
    pub fn from_path(path: &Path) -> Result<Self> {
        match path.extension().and_then(|s| s.to_str()) {
            Some(s) if s.eq_ignore_ascii_case("si3") => Ok(Self::Si3),
            Some(s) if s.eq_ignore_ascii_case("si4") => Ok(Self::Si4),
            Some(s) if s.eq_ignore_ascii_case("si5") => Ok(Self::Si5),
            _ => Err(Error::Unsupported("SCID family")),
        }
    }
}
/// Open budgets and explicit legacy text encoding for read-only SCID databases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub legacy: source::Limits,
    pub si5: source5::Limits,
    pub encoding: codec::TextEncoding,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            legacy: source::Limits::default(),
            si5: source5::Limits::default(),
            encoding: codec::TextEncoding::Utf8,
        }
    }
}
enum InnerDatabase {
    Legacy(Box<driver::Database>),
    Si5(Box<driver5::Database5>),
}
/// Read-only multi-generation SCID database handle (`SI3`, `SI4`, `SI5`).
pub struct Database {
    family: Family,
    inner: InnerDatabase,
}
impl Database {
    /// Open a read-only SCID database from its `.si3`, `.si4`, or `.si5` index path.
    pub fn open(path: &Path, options: Options, cancel: &Cancel) -> Result<Self> {
        cancel.check()?;
        let family = Family::from_path(path)?;
        let inner = match family {
            Family::Si3 | Family::Si4 => InnerDatabase::Legacy(Box::new(
                driver::Database::open_encoded(path, options.legacy, options.encoding)?,
            )),
            Family::Si5 => InnerDatabase::Si5(Box::new(driver5::Database5::open(
                path,
                options.si5,
                options.encoding,
                cancel,
            )?)),
        };
        cancel.check()?;
        Ok(Self { family, inner })
    }
    /// Physical SCID generation opened by this handle.
    pub fn family(&self) -> Family {
        self.family
    }
}
enum InnerSession<'a> {
    Legacy(&'a driver::Session<'a>),
    Si5(&'a driver5::Session5<'a>),
}
/// Scoped read-only SCID session implementing canonical `chessdb` read and query traits.
pub struct Session<'a>(InnerSession<'a>);
impl Session<'_> {
    /// Explicitly prepare bounded in-memory reachability certificates (`1..=8` workers).
    pub fn prepare_reachability_with_workers(
        &self,
        max_bytes: usize,
        workers: usize,
    ) -> Result<()> {
        match self.0 {
            InnerSession::Legacy(s) => s.prepare_reachability_with_workers(max_bytes, workers),
            InnerSession::Si5(s) => s.prepare_reachability_with_workers(max_bytes, workers),
        }
    }
    /// Explicitly prepare bounded in-memory legacy metadata postings (`SI3`/`SI4`).
    pub fn prepare_postings(&self, max_bytes: usize) -> Result<()> {
        match self.0 {
            InnerSession::Legacy(s) => s.prepare_postings(max_bytes),
            InnerSession::Si5(_) => Ok(()),
        }
    }
}
/// Reusable per-session record-read scratch buffers.
#[derive(Default)]
pub struct Scratch {
    legacy: driver::Scratch,
    si5: driver5::Scratch5,
}
pub use crate::opening::PreparedOpening;
impl DatabaseContract for Database {
    type Error = Error;
    type Session<'a> = Session<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&Session<'_>) -> Result<T>,
    ) -> Result<T> {
        match &self.inner {
            InnerDatabase::Legacy(db) => {
                db.read(cancel, |s| operation(&Session(InnerSession::Legacy(s))))
            }
            InnerDatabase::Si5(db) => {
                db.read(cancel, |s| operation(&Session(InnerSession::Si5(s))))
            }
        }
    }
}
// Do not introduce per-record dynamic dispatch. The enclosing operation
// delegates to the selected native implementation exactly once.
macro_rules! dispatch {
    ($self:expr,$method:ident($($arg:expr),*))=>{
        match $self.0{
            InnerSession::Legacy(s)=>s.$method($($arg),*),
            InnerSession::Si5(s)=>s.$method($($arg),*),
        }
    }
}
impl SessionContract for Session<'_> {
    type Error = Error;
    fn driver(&self) -> DriverDescriptor {
        dispatch!(self, driver())
    }
    fn profiles(&self) -> &[SupportedProfile] {
        dispatch!(self, profiles())
    }
    fn snapshot(&self) -> Snapshot {
        dispatch!(self, snapshot())
    }
    fn consistency(&self) -> Consistency {
        dispatch!(self, consistency())
    }
}
impl RecordBrowse for Session<'_> {
    fn supports_eligibility(&self, scope: Eligibility) -> bool {
        dispatch!(self, supports_eligibility(scope))
    }
    fn supports_browse_count(&self, scope: Eligibility) -> bool {
        dispatch!(self, supports_browse_count(scope))
    }
    fn browse(&self, scope: Eligibility, request: &PageRequest) -> Result<Page> {
        dispatch!(self, browse(scope, request))
    }
}
impl RecordRead for Session<'_> {
    type Scratch = Scratch;
    type Coverage = logical_reader::Coverage;
    fn read_record(&self, id: GameId, scratch: &mut Scratch) -> Result<ReadRecord<Self::Coverage>> {
        match self.0 {
            InnerSession::Legacy(s) => s.read_record(id, &mut scratch.legacy),
            InnerSession::Si5(s) => s.read_record(id, &mut scratch.si5),
        }
    }
}
impl HeaderReader for Session<'_> {
    fn field_origin(&self, field: Field) -> Option<header::Origin> {
        dispatch!(self, field_origin(field))
    }
    fn max_header_batch(&self) -> NonZeroUsize {
        dispatch!(self, max_header_batch())
    }
    fn visit_headers<V: header::Visitor>(
        &self,
        request: header::Request<'_>,
        visitor: &mut V,
    ) -> std::result::Result<(), VisitError<Error, V::Error>> {
        dispatch!(self, visit_headers(request, visitor))
    }
}
impl RecordIdentityInspection for Session<'_> {
    fn record_identity(&self, id: GameId) -> Result<RecordIdentity> {
        dispatch!(self, record_identity(id))
    }
}
impl LifecycleRead for Session<'_> {
    fn supports_selection(&self, scope: Eligibility, state: StateSelection) -> bool {
        dispatch!(self, supports_selection(scope, state))
    }
    fn browse_selected(
        &self,
        scope: Eligibility,
        state: StateSelection,
        request: &PageRequest,
    ) -> Result<Page> {
        dispatch!(self, browse_selected(scope, state, request))
    }
    fn read_selected(
        &self,
        id: GameId,
        scratch: &mut Scratch,
    ) -> Result<ReadRecord<Self::Coverage>> {
        match self.0 {
            InnerSession::Legacy(s) => s.read_selected(id, &mut scratch.legacy),
            InnerSession::Si5(s) => s.read_selected(id, &mut scratch.si5),
        }
    }
}
// The two native families currently advertise the same experimental
// contract; neither gains capabilities merely by entering this facade.
impl QueryPages for Session<'_> {
    fn capabilities(&self) -> impl Capabilities + '_ {
        driver::SessionCaps { witnesses: false }
    }
    fn page(&self, query: &Query, request: &PageRequest, cancel: Cancellation<'_>) -> Result<Page> {
        dispatch!(self, page(query, request, cancel))
    }
}
impl QueryWitnesses for Session<'_> {
    fn witness_capabilities(&self) -> impl Capabilities + '_ {
        driver::SessionCaps { witnesses: true }
    }
    fn record_witnesses(
        &self,
        id: GameId,
        query: &Query,
        cancel: Cancellation<'_>,
    ) -> Result<Option<Vec<Witness>>> {
        dispatch!(self, record_witnesses(id, query, cancel))
    }
}
impl SearchCount for Session<'_> {
    fn query_count(&self, query: &Query) -> Result<u64> {
        dispatch!(self, query_count(query))
    }
}
impl OpeningCount for Session<'_> {
    fn opening_count(&self, query: &Query, target: &query::ExactPosition) -> Result<u64> {
        dispatch!(self, opening_count(query, target))
    }
}
impl OpeningStatistics for Session<'_> {
    fn opening_statistics(
        &self,
        query: &Query,
        target: &query::ExactPosition,
    ) -> Result<query::OpeningStatistics> {
        dispatch!(self, opening_statistics(query, target))
    }
}
impl OpeningRows for Session<'_> {
    fn opening_rows(
        &self,
        query: &Query,
        target: &query::ExactPosition,
        request: &PageRequest,
    ) -> Result<query::OpeningRows> {
        dispatch!(self, opening_rows(query, target, request))
    }
}
impl PreparedOpeningExplorer for Session<'_> {
    type Prepared = PreparedOpening;
    fn prepare_opening(
        &self,
        query: &Query,
        target: &query::ExactPosition,
        limits: OpeningPreparationLimits,
    ) -> Result<Self::Prepared> {
        dispatch!(self, prepare_opening(query, target, limits))
    }
    fn prepared_opening_count(&self, prepared: &Self::Prepared) -> Result<u64> {
        dispatch!(self, prepared_opening_count(prepared))
    }
    fn prepared_opening_statistics(
        &self,
        prepared: &Self::Prepared,
    ) -> Result<query::OpeningStatistics> {
        dispatch!(self, prepared_opening_statistics(prepared))
    }
    fn prepared_opening_rows(
        &self,
        prepared: &Self::Prepared,
        query: &Query,
        target: &query::ExactPosition,
        request: &PageRequest,
    ) -> Result<query::OpeningRows> {
        dispatch!(
            self,
            prepared_opening_rows(prepared, query, target, request)
        )
    }
}
impl RecordStream for Session<'_> {
    type Coverage = logical_reader::Coverage;
    fn stream_records<V>(
        &self,
        scope: Eligibility,
        visit: impl FnMut(ReadRecord<Self::Coverage>) -> std::result::Result<(), V>,
    ) -> std::result::Result<RecordCatalogue, VisitError<Error, V>> {
        dispatch!(self, stream_records(scope, visit))
    }
}
/// Public read-only multi-generation SCID driver factory (`forceply.scidvault`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Driver;
impl DatabaseDriver for Driver {
    type Source = PathBuf;
    type Options = Options;
    type Database = Database;
    fn descriptor(&self) -> DriverDescriptor {
        DriverDescriptor::new("forceply.scidvault", "ScidVault")
    }
    fn open(&self, source: PathBuf, options: Options, cancel: &Cancel) -> Result<Database> {
        Database::open(&source, options, cancel)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unified_legacy_writer_fixture_and_native_session() {
        use chessdb::{
            metadata::{Fact, PartialDate, Score},
            record::{
                Annotation, Entity, Game, Header, Line, Node, Start,
                records::{PlayableRecord, RecordAttributes},
            },
        };
        struct Temp(PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let temp =
            Temp(std::env::temp_dir().join(format!("scidvault-generation-{}", std::process::id())));
        let cancel = Cancel::default();
        let word =
            gigachess::Move::quiet(gigachess::Square::new(12), gigachess::Square::new(28)).word();
        let game = Game {
            header: Header {
                id: GameId(0),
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
                    year: 2000,
                    month: Some(2),
                    day: Some(29),
                },
                white_elo: Fact::Value(2400),
                black_elo: Fact::Missing,
                result: Fact::Value(Score::Draw),
                eco: None,
                round: None,
                tags: Default::default(),
                mainline_plies: 1,
            },
            start: Start::Standard,
            line: Line {
                initial_comments: vec![],
                moves: vec![Node {
                    word,
                    annotation: Annotation {
                        before: vec![],
                        after: vec![],
                        nags: vec![],
                    },
                    alternatives: vec![],
                }],
            },
        };
        let record = PlayableRecord {
            attributes: RecordAttributes::authored(&game).unwrap(),
            game,
        };
        codec::logical_writer::create4(&temp.0, [Ok(&record), Ok(&record)], &cancel).unwrap();
        let path = temp.0.join("database.si4");
        let native = driver::Database::open(&path, Options::default().legacy).unwrap();
        let unified = Database::open(&path, Options::default(), &cancel).unwrap();
        let all = Query::new(query::Expr::True);
        let reference = native
            .read(&cancel, |s| {
                s.read_record(GameId(0), &mut driver::Scratch::default())
            })
            .unwrap();
        unified
            .read(&cancel, |s| {
                assert!(matches!(s.0, InnerSession::Legacy(_)));
                assert_eq!(s.query_count(&all)?, 2);
                assert_eq!(
                    s.browse(Eligibility::Games, &PageRequest::new(1)?)?.ids,
                    [GameId(0)]
                );
                let actual = s.read_record(GameId(0), &mut Scratch::default())?;
                // Handle-local provenance can contain snapshot identity, so
                // compare the logical record plus portable coverage separately.
                assert_eq!(actual.record.game, reference.record.game);
                assert_eq!(actual.state, reference.state);
                use chessdb::read::ProjectionCoverage;
                assert_eq!(actual.coverage.summary(), reference.coverage.summary());
                let target = query::ExactPosition::from_board(&gigachess::Board::startpos());
                assert_eq!(s.opening_count(&all, &target)?, 2);
                let mut seen = 0;
                let catalogue = s
                    .stream_records(Eligibility::Games, |r| {
                        assert_eq!(r.record.game.line.moves[0].word, word);
                        seen += 1;
                        Ok::<(), ()>(())
                    })
                    .unwrap();
                assert_eq!(seen, 2);
                assert_eq!(catalogue.selected, 2);
                Ok(())
            })
            .unwrap();
        cancel.cancel();
        assert!(matches!(
            unified.read(&cancel, |_| Ok(())),
            Err(Error::Cancelled)
        ));
    }
    #[test]
    fn unified_native_read_and_cursor_identity() {
        let cancel = Cancel::default();
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let db = Driver
            .open(path.clone(), Options::default(), &cancel)
            .unwrap();
        let mut scratch = Scratch::default();
        let cursor = db
            .read(&cancel, |s| {
                assert!(matches!(s.0, InnerSession::Si5(_)));
                let all = Query::new(query::Expr::True);
                assert_eq!(s.query_count(&all)?, 112);
                let record = s.read_record(GameId(0), &mut scratch)?;
                assert!(record.record.game.start.board()?.is_chess960());
                let page = s.browse(Eligibility::Games, &PageRequest::new(1)?)?;
                assert_eq!(page.ids, [GameId(0)]);
                Ok(page.next.expect("nonterminal page"))
            })
            .unwrap();
        let other = Database::open(&path, Options::default(), &cancel).unwrap();
        other
            .read(&cancel, |s| {
                assert!(
                    s.browse(Eligibility::Games, &PageRequest::new(1)?.after(cursor))
                        .is_err()
                );
                Ok(())
            })
            .unwrap();
        assert_eq!(Family::from_path(Path::new("example.SI3")), Ok(Family::Si3));
        assert_eq!(Family::from_path(Path::new("example.si4")), Ok(Family::Si4));
        assert!(Family::from_path(Path::new("example.pgn")).is_err());
    }
}
