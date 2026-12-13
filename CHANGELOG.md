# Changelog

## 0.2.0 (unreleased — release candidate)

### Foundation & Public Driver Activation
- Upgraded to `gigachess 0.5.1`, `chessdb 0.4.0`, `chessdb-exec 0.4.0`, and `chessdb-conformance 0.4.0` (single nominal `Board96` and `chessdb` type identity).
- Activated the public `scidvault` `0.2.0` API (`Driver`, `Database`, `Session`, `Family`, `Options`, `Scratch`, `PreparedOpening`, `SessionCaps`, `Coverage`, `LegacyLimits`, `Si5Limits`, `TextEncoding`, and `si4_export`).
- Stabilized handle-local `Snapshot` identity across consecutive `Database::read` scopes on the same open `Database` handle while preserving `Error::StaleCursor` across distinct handles.

### Prepared Opening Explorer (Workstream C6)
- Implemented `chessdb::read::PreparedOpeningExplorer` across `SI3`, `SI4`, and `SI5` families with owned, snapshot-bound `scidvault::PreparedOpening` handles, `OpeningPreparationLimits` enforcement, and `chessdb_conformance::check_prepared_opening` parity.

### Native Traversal & Query Performance (Workstreams C2, C3, C4, C7)
- Tracked per-slot piece roles in `PieceLists` to eliminate repeated `board.piece_at(from)` bitboard scans during SCID move decoding.
- Added demand-specialized replay scanners (`scan_owned_projection`, `scan_post_boards_variant`, `scan_query_boards_variant`) avoiding unconditional 96-byte `before` copies, 204-byte variation-parent snapshots, Zobrist hashing, and checker computation when undemanded.
- Wired `chessdb_exec::MainlineKernel` into `search.rs` for Boolean mainline early termination.
- Implemented direct packed-date `CompiledDateRange::evaluate_ymd` counting in `driver.rs` and `driver5.rs`, recovering E15 date-count speedups across constant, clustered, alternating, and diverse distributions without alternating-date regressions.
