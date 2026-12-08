//! Internal SI5 realization of the same canonical ChessDB session contracts.
//! No public format activation or unsupported query/search profile is implied.
use crate::{
    codec,
    driver::{new_snapshot, ordered_page, selection, source_error},
    logical_reader,
    metadata_projection::HeaderView5,
    search, source5,
};
use chessdb::{
    GameId,
    header::{self, HeaderReader},
    lifecycle::{
        self, LifecycleRead, RecordIdentity, RecordIdentityInspection, RecordState, StateSelection,
    },
    metadata::Field,
    profile::{Profile, SupportedProfile},
    query::{Cancellation, Capabilities, Eligibility, Page, PageRequest, RecordKind, Snapshot},
    read::{
        Consistency, Database as DatabaseContract, DriverDescriptor, ReadRecord, RecordBrowse,
        RecordCatalogue, RecordRead, RecordStream, Session as SessionContract, VisitError,
    },
    record::{Cancel, Error},
};
use std::{num::NonZeroUsize, path::Path};

type Result<T> = std::result::Result<T, Error>;

pub(crate) struct Database5 {
    source: source5::Source,
    snapshot: Snapshot,
}

impl Database5 {
    pub fn open(
        path: &Path,
        limits: source5::Limits,
        encoding: codec::TextEncoding,
        cancel: &Cancel,
    ) -> Result<Self> {
        cancel.check()?;
        let source =
            source5::Source::open(path, limits, encoding, Some(&|| cancel.check().is_err()))
                .map_err(source_error)?;
        cancel.check()?;
        Ok(Self {
            source,
            snapshot: new_snapshot()?,
        })
    }
}

pub(crate) struct Session5<'a> {
    source: &'a source5::Session<'a>,
    snapshot: Snapshot,
    cancel: &'a Cancel,
}

#[derive(Default)]
pub(crate) struct Scratch5 {
    raw: source5::Scratch,
    projection: logical_reader::Scratch,
}

impl DatabaseContract for Database5 {
    type Error = Error;
    type Session<'a> = Session5<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&Self::Session<'_>) -> Result<T>,
    ) -> Result<T> {
        cancel.check()?;
        // Like the legacy family, allow callbacks to explicitly handle
        // cancellation. Individual operations check their scoped token.
        self.source
            .read(None, |native| {
                Ok(operation(&Session5 {
                    source: native,
                    snapshot: self.snapshot,
                    cancel,
                }))
            })
            .map_err(source_error)?
    }
}

const PROFILES: [SupportedProfile; 5] = [
    SupportedProfile::experimental(Profile::RecordBrowse),
    SupportedProfile::experimental(Profile::RecordRead),
    SupportedProfile::experimental(Profile::HeaderProjection),
    SupportedProfile::experimental(Profile::LifecycleRead),
    SupportedProfile::experimental(Profile::RecordStream),
];

impl Session5<'_> {
    fn slot(&self, id: GameId) -> Result<usize> {
        let i = usize::try_from(id.0).map_err(|_| Error::NotFound)?;
        if i >= self.source.len() {
            return Err(Error::NotFound);
        }
        Ok(i)
    }

    fn header(&self, id: GameId) -> Result<HeaderView5<'_>> {
        let row = self.source.row(self.slot(id)?).ok_or(Error::NotFound)?;
        let mut raw = [None; 5];
        for (out, (kind, native_id)) in raw
            .iter_mut()
            .zip([0, 0, 1, 2, 3].into_iter().zip(row.ids()))
        {
            *out = self.source.names().get(kind, native_id);
        }
        Ok(HeaderView5::new5(row, raw, self.source.encoding()))
    }

    fn state(&self, id: GameId) -> Result<RecordState> {
        let row = self.source.row(self.slot(id)?).ok_or(Error::NotFound)?;
        Ok(if row.flags() & 8 == 0 {
            RecordState::Active
        } else {
            RecordState::MarkedDeleted
        })
    }

    fn read_any(
        &self,
        id: GameId,
        scratch: &mut Scratch5,
    ) -> Result<ReadRecord<logical_reader::Coverage>> {
        self.cancel.check()?;
        let state = self.state(id)?;
        let native = self
            .source
            .record(
                self.slot(id)?,
                &mut scratch.raw,
                Some(&|| self.cancel.check().is_err()),
            )
            .map_err(source_error)?;
        let (record, coverage) = logical_reader::project5(
            id,
            self.snapshot,
            native.row_view(),
            native.names(),
            native.encoding(),
            native.body(),
            &mut scratch.projection,
            self.cancel,
        )?;
        self.cancel.check()?;
        Ok(ReadRecord {
            record,
            coverage,
            state,
        })
    }
}

impl SessionContract for Session5<'_> {
    type Error = Error;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("forceply.scidvault", "ScidVault")
    }
    fn profiles(&self) -> &[SupportedProfile] {
        &PROFILES
    }
    fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableByContract
    }
}
impl RecordBrowse for Session5<'_> {
    fn supports_eligibility(&self, scope: Eligibility) -> bool {
        scope == Eligibility::Games
    }
    fn supports_browse_count(&self, scope: Eligibility) -> bool {
        self.supports_eligibility(scope)
    }
    fn browse(&self, scope: Eligibility, request: &PageRequest) -> Result<Page> {
        self.browse_selected(scope, StateSelection::Active, request)
    }
}
impl RecordRead for Session5<'_> {
    type Scratch = Scratch5;
    type Coverage = logical_reader::Coverage;
    fn read_record(
        &self,
        id: GameId,
        scratch: &mut Scratch5,
    ) -> Result<ReadRecord<Self::Coverage>> {
        self.cancel.check()?;
        if self.state(id)? != RecordState::Active {
            return Err(Error::NotFound);
        }
        self.read_any(id, scratch)
    }
}
impl HeaderReader for Session5<'_> {
    fn field_origin(&self, field: Field) -> Option<header::Origin> {
        search::MainlineCaps
            .field(field)
            .then_some(header::Origin::Indexed)
    }
    fn max_header_batch(&self) -> NonZeroUsize {
        NonZeroUsize::new(4096).unwrap()
    }
    fn visit_headers<V: header::Visitor>(
        &self,
        request: header::Request<'_>,
        visitor: &mut V,
    ) -> std::result::Result<(), VisitError<Error, V::Error>> {
        request.validate(self).map_err(VisitError::Request)?;
        self.cancel.check().map_err(VisitError::Driver)?;
        for &id in request.ids {
            self.cancel.check().map_err(VisitError::Driver)?;
            let h = self.header(id).map_err(VisitError::Driver)?;
            visitor
                .header(id, header::Projection::new(request.fields, &h))
                .map_err(VisitError::Visitor)?;
        }
        self.cancel.check().map_err(VisitError::Driver)
    }
}
impl RecordIdentityInspection for Session5<'_> {
    fn record_identity(&self, id: GameId) -> Result<RecordIdentity> {
        self.cancel.check()?;
        Ok(RecordIdentity {
            id,
            kind: Some(RecordKind::Game),
            state: self.state(id)?,
        })
    }
}
impl LifecycleRead for Session5<'_> {
    fn supports_selection(&self, kind: Eligibility, state: StateSelection) -> bool {
        self.supports_eligibility(kind)
            && matches!(
                state,
                StateSelection::Active | StateSelection::MarkedDeleted | StateSelection::Any
            )
    }
    fn browse_selected(
        &self,
        kind: Eligibility,
        state: StateSelection,
        request: &PageRequest,
    ) -> Result<Page> {
        selection(kind)?;
        if !self.supports_selection(kind, state) {
            return Err(Error::Unsupported("SCID lifecycle selection"));
        }
        let query = lifecycle::selection_query(kind, state);
        let stopped = || self.cancel.check().is_err();
        ordered_page(
            self.snapshot,
            &query,
            request,
            self.source.len(),
            Cancellation(Some(&stopped)),
            |i| Ok(state.accepts(self.state(GameId(i as u64))?)),
            |i, sort| Ok(sort.key(GameId(i as u64), &self.header(GameId(i as u64))?)?),
        )
    }
    fn read_selected(
        &self,
        id: GameId,
        scratch: &mut Scratch5,
    ) -> Result<ReadRecord<Self::Coverage>> {
        self.read_any(id, scratch)
    }
}
impl RecordStream for Session5<'_> {
    type Coverage = logical_reader::Coverage;
    fn stream_records<V>(
        &self,
        scope: Eligibility,
        mut visit: impl FnMut(ReadRecord<Self::Coverage>) -> std::result::Result<(), V>,
    ) -> std::result::Result<RecordCatalogue, VisitError<Error, V>> {
        selection(scope).map_err(VisitError::Request)?;
        self.cancel.check().map_err(VisitError::Driver)?;
        let mut catalogue = RecordCatalogue::default();
        let mut scratch = Scratch5::default();
        for i in 0..self.source.len() {
            self.cancel.check().map_err(VisitError::Driver)?;
            let id = GameId(i as u64);
            let state = self.state(id).map_err(VisitError::Driver)?;
            catalogue
                .observe_state(Some(RecordKind::Game), state)
                .map_err(VisitError::Driver)?;
            if state != RecordState::Active {
                continue;
            }
            visit(
                self.read_any(id, &mut scratch)
                    .map_err(VisitError::Driver)?,
            )
            .map_err(VisitError::Visitor)?;
            catalogue.delivered().map_err(VisitError::Driver)?;
        }
        self.cancel.check().map_err(VisitError::Driver)?;
        Ok(catalogue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::{
        metadata::{Fact, MetadataView, NumberField, PlayerSide, RatingKind, TextField},
        read::ProjectionCoverage,
    };
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    struct Temp(PathBuf);
    impl Temp {
        fn fixture() -> (Self, PathBuf) {
            let dir = std::env::temp_dir().join(format!(
                "scidvault-contract5-{}-{}",
                std::process::id(),
                NEXT_TEMP.fetch_add(1, Ordering::Relaxed),
            ));
            fs::create_dir(&dir).unwrap();
            let temp = Self(dir);
            let original = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
            let path = temp.0.join("records.si5");
            let data = fs::read(&original).unwrap();
            let index = codec::si5::Index::parse(&data).unwrap();
            let mut rows = Vec::new();
            for i in 0..3 {
                let mut row = index.view(i).unwrap().decode();
                if i == 1 {
                    row.flags |= 8;
                }
                rows.extend_from_slice(&row.encode().unwrap());
            }
            fs::write(&path, rows).unwrap();
            for ext in ["sn5", "sg5"] {
                fs::copy(original.with_extension(ext), path.with_extension(ext)).unwrap();
            }
            (temp, path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn open(path: &Path, cancel: &Cancel) -> Result<Database5> {
        Database5::open(
            path,
            source5::Limits::default(),
            codec::TextEncoding::Utf8,
            cancel,
        )
    }

    struct Visitor {
        ids: Vec<GameId>,
        fail_after: Option<usize>,
    }
    impl header::Visitor for Visitor {
        type Error = &'static str;
        fn header<V: MetadataView>(
            &mut self,
            id: GameId,
            view: header::Projection<'_, V>,
        ) -> std::result::Result<(), Self::Error> {
            assert!(matches!(
                view.get(Field::Text(TextField::White)),
                Some(header::Value::Text(Fact::Value(_)))
            ));
            self.ids.push(id);
            if self.fail_after == Some(self.ids.len()) {
                Err("visitor failure")
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn canonical_session_profiles_and_lifecycle() {
        let (_temp, path) = Temp::fixture();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        let cursor = db
            .read(&cancel, |s| {
                assert_eq!(s.profiles(), &PROFILES);
                assert_eq!(s.consistency(), Consistency::ImmutableByContract);
                let first = s.browse(Eligibility::Games, &PageRequest::new(1)?)?;
                assert_eq!(first.ids, [GameId(0)]);
                assert_eq!(first.exact_total, None);
                let cursor = first.next.unwrap();
                let next = s.browse(
                    Eligibility::Games,
                    &PageRequest::new(1)?.after(cursor.clone()),
                )?;
                assert_eq!(next.ids, [GameId(2)]);
                assert!(next.next.is_none());
                assert_eq!(
                    s.browse(Eligibility::Games, &PageRequest::count_only())?
                        .exact_total,
                    Some(2)
                );
                assert_eq!(
                    s.browse_selected(
                        Eligibility::Games,
                        StateSelection::MarkedDeleted,
                        &PageRequest::new(3)?.with_total()
                    )?
                    .ids,
                    [GameId(1)]
                );
                assert_eq!(
                    s.record_identity(GameId(1))?.state,
                    RecordState::MarkedDeleted
                );
                assert_eq!(
                    s.read_record(GameId(1), &mut Scratch5::default()),
                    Err(Error::NotFound)
                );
                let deleted = s.read_selected(GameId(1), &mut Scratch5::default())?;
                assert_eq!(deleted.state, RecordState::MarkedDeleted);
                assert!(deleted.record.game.start.board()?.is_chess960());
                assert_eq!(deleted.record.game.header.id, GameId(1));
                assert_eq!(
                    deleted
                        .record
                        .attributes
                        .provenance
                        .as_ref()
                        .unwrap()
                        .source_record(),
                    Some(GameId(1))
                );
                let h = s.header(GameId(1))?;
                for side in [PlayerSide::White, PlayerSide::Black] {
                    for kind in RatingKind::all() {
                        assert_eq!(h.rating(side, kind), deleted.record.rating(side, kind));
                    }
                }
                assert_eq!(
                    deleted.coverage.summary().inventory(),
                    chessdb::annotation::Inventory::NativeSource
                );
                let mut ids = Vec::new();
                let catalogue = s
                    .stream_records(Eligibility::Games, |r| {
                        ids.push(r.record.game.header.id);
                        Ok::<_, Error>(())
                    })
                    .map_err(|e| Error::Internal(e.to_string()))?;
                assert_eq!(ids, [GameId(0), GameId(2)]);
                assert_eq!(catalogue.active.games, 2);
                assert_eq!(catalogue.marked_deleted.games, 1);
                assert_eq!(catalogue.selected, 2);
                let mut count = 0;
                assert!(matches!(
                    s.stream_records(Eligibility::Games, |_| {
                        count += 1;
                        Err("consumer rejected")
                    }),
                    Err(VisitError::Visitor("consumer rejected"))
                ));
                assert_eq!(count, 1);
                let requested = [GameId(2), GameId(0), GameId(2), GameId(1)];
                let fields = [Field::Text(TextField::White)];
                let mut visitor = Visitor {
                    ids: Vec::new(),
                    fail_after: None,
                };
                s.visit_headers(header::Request::indexed(&requested, &fields), &mut visitor)
                    .unwrap();
                assert_eq!(visitor.ids, requested);
                visitor.ids.clear();
                visitor.fail_after = Some(2);
                assert!(matches!(
                    s.visit_headers(header::Request::indexed(&requested, &fields), &mut visitor),
                    Err(VisitError::Visitor("visitor failure"))
                ));
                assert_eq!(visitor.ids, requested[..2]);
                visitor.ids.clear();
                assert!(matches!(
                    s.visit_headers(
                        header::Request::indexed(
                            &requested,
                            &[Field::Number(NumberField::MainlinePlies)]
                        ),
                        &mut visitor
                    ),
                    Err(VisitError::Request(Error::Unsupported(_)))
                ));
                assert!(visitor.ids.is_empty());
                Ok(cursor)
            })
            .unwrap();
        let other = open(&path, &cancel).unwrap();
        assert!(matches!(
            other.read(&cancel, |s| s
                .browse(Eligibility::Games, &PageRequest::new(1)?.after(cursor))),
            Err(Error::StaleCursor)
        ));
    }

    #[test]
    fn cancellation_and_mutation_do_not_publish_success() {
        let (_temp, path) = Temp::fixture();
        let cancel = Cancel::default();
        let db = open(&path, &cancel).unwrap();
        db.read(&cancel, |s| {
            cancel.cancel();
            assert_eq!(
                s.read_record(GameId(0), &mut Scratch5::default()),
                Err(Error::Cancelled)
            );
            assert!(matches!(
                s.stream_records(Eligibility::Games, |_| Ok::<_, Error>(())),
                Err(VisitError::Driver(Error::Cancelled))
            ));
            // Callback explicitly handled cancellation, as in SI3/4.
            Ok(())
        })
        .unwrap();
        assert!(matches!(
            db.read(&cancel, |_| Ok(())),
            Err(Error::Cancelled)
        ));
        assert!(matches!(open(&path, &cancel), Err(Error::Cancelled)));
        let fresh = Cancel::default();
        assert_eq!(
            db.read(&fresh, |s| {
                let _ = s.read_record(GameId(0), &mut Scratch5::default())?;
                fs::write(path.with_extension("sg5"), [0u8]).unwrap();
                Ok(())
            }),
            Err(Error::Conflict)
        );
    }
}
