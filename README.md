# ScidVault

Native read-only SCID (`SI3`/`SI4`/`SI5`) database driver and explicit staged `SI4` logical export for Rust and the [`chessdb`](https://github.com/forceply/chessdb) ecosystem, maintained by ForcePly.

## Capabilities (`0.2.0`)

- **Unified read-only `chessdb` driver**: `scidvault::Driver` and `scidvault::Database` open `.si3`, `.si4`, and `.si5` database families through `chessdb::read::Database`, advertising `0.4.0` experimental profiles including `Profile::PreparedOpeningExplorer`.
- **Owned, snapshot-bound `PreparedOpeningExplorer`**: `scidvault::PreparedOpening` survives across `Database::read` sessions on the same handle while rejecting stale cross-handle snapshots (`Error::StaleCursor`) and enforcing `OpeningPreparationLimits`.
- **Explicit staged `SI4` export**: `scidvault::si4_export::{create, create_with_policy}` builds fresh `.si4`/`.sn4`/`.sg4` databases from canonical `PlayableRecord` streams with explicit loss-policy accounting.
- **Explicit limitations**: Read-only access for `SI3`/`SI4`/`SI5`; no `SI5` write, in-place mutation, or compaction capability is claimed.

## Qualification & Documentation

See the [user guide](docs/user-guide.md) for installation, supported operations, migration and limitations. The [public qualification workflows](https://github.com/forceply/scidvault/actions) document the tested scopes. This release uses the matching ChessDB 0.4.0 and GigaChess 0.5.1 registry packages. Keep companion files together and prevent external mutation during reads. Prepared opening is explicit and resource-limited, and does not change the native storage format.

## Acknowledgments

We gratefully acknowledge [Brett](https://github.com/Lakis01/Brett), by Markus Hinterreiter and contributors, for its independent MIT-licensed SCID implementation. ScidVault adapts selected permissively licensed native format code, preserves original authorship and notices, and records its source history and modifications. We do not claim their implementation as our own. See `THIRD_PARTY_NOTICES.md` and `docs/provenance.md`.

Independent of Brett, SCID, SCID vs. PC and BlindBase; no endorsement implied. Intended to serve any application through ChessDB and GigaChess. MIT license; third-party notices remain applicable.
