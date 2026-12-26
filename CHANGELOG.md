# Changelog

## 0.3.0 (release candidate)

### ForcePly Foundation Upgrade
- Upgraded to published crates.io `gigachess =0.6.0` (with zero-dependency `replay-foundation` feature), `chessdb =0.5.0`, `chessdb-exec =0.5.0`, and `chessdb-conformance =0.5.0` across the main crate and all qualification sub-crates, preserving single nominal `Board96`/`ChessDB` type identity, pure-Rust MIT dependencies, and Rust 1.88 MSRV.
- Verified exact crates.io archive SHA-256 checksums and VCS source revisions in `docs/provenance/locked-dependencies.json`.

### Selective Native Research Recovery & SI5 Traversal Convergence
- Recovered and expanded the public query golden suite (`tests/public_query_golden.rs`) covering ordered IDs, paged resume, variation witnesses, annotations, Chess960 `geometry.si5`, reached corruption, and deterministic cancellation.
- Adopted `gigachess 0.6.0` `Board::play_fast_event_independent` on non-cache replay paths in `src/codec.rs`, combined with direct single-byte `Cursor::byte`, guarded `followed_by_variation()` suffix lookahead, and `parent_valid` state tracking without unconditional 232-byte `Option<State>` writes.
- Optimized owned logical record construction in `src/logical_reader.rs` by reusing the `lines` stack in `Scratch`, skipping `attach()` when comment spans are empty, skipping `normalize()` on variation-free games, guarding empty tag lookups, and using a fixed `EXTRA_RATINGS` constant array.
- Adopted `chessdb-exec 0.5.0` zero-copy event advancement (`MainlineKernelState::advance_event`, `ReplayState::observe_mainline_id_board_and_stop` + `advance_event`, and `residual_mainline_kernel()` / `evaluate_metadata_prefix()` for `Metadata AND Board` conjunctions), eliminating per-ply 96-byte `before: Board` copies on mainline ID queries while preserving typed `MainlineKernel::Material` dispatch.
- Integrated isolated metadata/date count specialization (`RowView::packed_date::<EVENT>()`, `direct_date_field_count::<EVENT>()`, `direct_metadata_count()`) and cancellation-preserving unrestricted opening count (`contains_with_continuation_poll5`).
- Evaluated and withdrew `ExactPositionProbe` on shallow/uncertified exact and opening loops after paired profiling showed per-check popcount overhead outweighed pruning gains on uncertified scans.

### Release Engineering
- Generalized `scripts/release/staged_registry.py`, `.github/workflows/rust-checks.yml`, `.github/workflows/scidvault-020-qualification.yml`, `.github/workflows/scidvault-020-registry-qualification.yml`, and `.github/workflows/registry-release.yml` into version-agnostic workflows with `vX.Y.Z` tag validation, non-publishing rehearsal, Rust 1.88 MSRV checks, pinned Cargo 1.97.1 packaging, exact archive SHA-256 verification, optional crates.io Trusted Publishing (OIDC) support, and safe idempotent retries.
- Deferred fresh SI5 creation, in-place database editing/deletion/compaction, persistent sidecar indexes, and standalone CLI expansion to separate owner-approved proposals.

## 0.2.0 — 2026-12-14 (published)

Published on crates.io (`scidvault-0.2.0.crate`, SHA-256 `be894e383d541cd87c919df65ccaeeff4857ef8318941f9fee1d5807d0e5554c`).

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
