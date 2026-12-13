//! Read-only native SCID (`SI3`/`SI4`/`SI5`) database driver and explicit staged
//! `SI4` logical export for the [`chessdb`] ecosystem.
//!
//! - Read-only access supports `.si3`, `.si4`, and `.si5` database families through
//!   [`Driver`] and [`Database`], implementing [`chessdb::read::Database`] and
//!   advertising qualified `0.4.0` experimental profiles (including
//!   [`chessdb::profile::Profile::PreparedOpeningExplorer`]).
//! - [`si4_export`] provides explicit staged creation of fresh `.si4`/`.sn4`/`.sg4`
//!   databases from canonical [`chessdb::record::records::PlayableRecord`] streams.
//!   No `SI5` write, in-place mutation, or compaction capability is claimed.
#![forbid(unsafe_code)]

#[allow(dead_code)]
mod codec;
#[allow(dead_code)]
mod source;

#[allow(dead_code)]
mod metadata_projection;

#[allow(dead_code)]
mod search;

#[allow(dead_code)]
mod tree;

#[allow(dead_code)]
mod annotations;

#[allow(dead_code)]
mod postings;

#[allow(dead_code)]
mod native_pages;

#[allow(dead_code)]
mod logical_reader;

#[allow(dead_code)]
mod driver;

#[allow(dead_code)]
mod driver5;

#[allow(dead_code)]
mod opening;

#[allow(dead_code)]
mod source5;

#[allow(dead_code)]
mod ranking;

pub use codec::TextEncoding;
pub use driver::SessionCaps;
pub use generation::{Database, Driver, Family, Options, PreparedOpening, Scratch, Session};
pub use logical_reader::Coverage;
pub use source::Limits as LegacyLimits;
pub use source5::Limits as Si5Limits;

/// Explicit staged fresh creation of legacy `SI4` databases from canonical
/// [`chessdb::record::records::PlayableRecord`] items.
pub mod si4_export {
    use chessdb::record::{Cancel, Error, records::PlayableRecord};
    use std::{borrow::Borrow, path::Path};

    pub use crate::codec::logical_writer::{ExportReport, LossPolicy};

    /// Stage, verify, and atomically link a fresh `database.{si4,sn4,sg4}` family
    /// inside a new directory `dest` (which must not already exist).
    pub fn create<R: Borrow<PlayableRecord>>(
        dest: &Path,
        records: impl IntoIterator<Item = Result<R, Error>>,
        cancel: &Cancel,
    ) -> Result<u64, Error> {
        crate::codec::logical_writer::create4(dest, records, cancel)
    }

    /// Stage, verify, and link a fresh `SI4` database with explicit opt-in metadata loss approval.
    pub fn create_with_policy<R: Borrow<PlayableRecord>>(
        dest: &Path,
        records: impl IntoIterator<Item = Result<R, Error>>,
        cancel: &Cancel,
        policy: LossPolicy,
    ) -> Result<ExportReport, Error> {
        crate::codec::logical_writer::create4_with_policy(dest, records, cancel, policy)
    }
}

#[cfg(test)]
mod si5_tests {
    use crate::source5;
    use crate::{
        codec,
        logical_reader::{Scratch, project5},
    };
    use chessdb::{GameId, query::Snapshot, record::Cancel};
    use std::path::Path;

    #[test]
    fn owned_geometry_retains_board96_and_native_provenance() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/scid5/fixtures/geometry-48130628491/geometry.si5");
        let db = source5::Source::open(
            &path,
            source5::Limits::default(),
            codec::TextEncoding::Utf8,
            None,
        )
        .unwrap();
        let mut raw = source5::Scratch::default();
        let mut owned = Scratch::default();
        let cancel = Cancel::default();
        let snapshot = Snapshot {
            source: [7; 16],
            generation: 0,
        };
        let result = db.read(None, |session| {
            for id in 0..session.len() {
                let r = session.record(id, &mut raw, None)?;
                let (record, coverage) = project5(
                    GameId(id as u64),
                    snapshot,
                    r.row_view(),
                    r.names(),
                    r.encoding(),
                    r.body(),
                    &mut owned,
                    &cancel,
                )
                .unwrap_or_else(|e| panic!("SI5 owned geometry {id}: {e}"));
                let board = record.game.start.board().unwrap();
                assert!(board.is_chess960(), "record {id}");
                assert_eq!(record.game.header.id, GameId(id as u64));
                assert_eq!(record.game.line.moves.len(), 3);
                let _ = coverage;
                record.attributes.validate_playable(&record.game).unwrap();
            }
            Ok(())
        });
        result.unwrap();
    }
}

#[allow(dead_code)]
mod generation;
