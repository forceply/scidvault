//! Native SCID driver under development.
//!
//! No supported format or public driver capabilities are declared until
//! independent qualification and complete logical coverage are established.
#![forbid(unsafe_code)]
// Internal implementation is deliberately not exported before qualification.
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
