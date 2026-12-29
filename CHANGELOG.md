# Changelog

## 0.3.1 — 2026-12-29 (published)

Published on [crates.io](https://crates.io/crates/scidvault/0.3.1) (archive SHA-256 `546ca6e3bf33c0f68a799a81ed568cb53032f3a5bf55fd2186278503fa401545`; exact source `e2202d3b977e31dec757f5e3657885d091ba5c78`).

### Published GigaChess foundation
- Resolve one exact published GigaChess 0.6.1 across runtime, ChessDB/ChessDB Exec and every qualification manifest. Actual SI3/SI4 typed export/read/count/opening regression verifies the previously misclassified standard custom FEN with opponent-only castling rights. Preserve MIT provenance, explicit variants and Rust 1.88 target.
- Final qualified runtime: 11/11 cross-platform and exact-predicate paired jobs, 19/19 exact-archive jobs; exact ordered output on real public 25K x64/ARM64, 100K and 1M SI5. All exact-count paired median changes are within 1.6%; no material stable regression. See [0.3.1 qualification](docs/performance-0.3.1.md) for absolute times, control variability and limitations.

### Exact decoded mainline length
- Support `NumberField::MainlinePlies` for SI3/SI4/SI5 typed metadata predicates, ordered query pages and metadata-filtered ordinary/prepared opening exploration. Counts are exact at zero, 1024 and beyond even when the packed index reports modulo 1024.
- Keep `ReportedCount(Plies)` modulo semantics and indexed-only header projection unchanged. Exact count is lazily computed from the existing checked move stream and full suffix; an earlier deciding metadata branch does not fetch unrelated bodies. Preserve typed source, malformed, unsupported, resource and cancellation errors.
- Fuse exact count-dependent opening selection with first matching position and continuation in one checked scan; preserve prepared snapshot and cursor semantics. No persistent count cache; the separate foundation patch is described above.
- Historical pre-foundation-upgrade paired public Lichess SI5 25k qualification: exact count 24,875 and exact opening 24,875, independently checked against owned records and ordinary row filtering; ordinary opening 56.48→56.44 ms vs 0.3.0, exact count 50.12 ms vs 145.35 ms owned record decode plus ID-set filtering. Exact native count was not supported in 0.3.0; the latter is an oracle/materialization comparison, not a version-to-version speed claim. See [0.3.1 qualification](docs/performance-0.3.1.md).

## 0.3.0 — 2026-12-26 (published)

Published on [crates.io](https://crates.io/crates/scidvault/0.3.0) (archive SHA-256 `8aac1e7295cb14af2f3a6c5c3fe6d93bc4e931249f26279a71442a0c4608dfb1`).

### ForcePly Foundation Upgrade
- Upgraded to published crates.io `gigachess =0.6.0` (with zero-dependency `replay-foundation` feature), `chessdb =0.5.0`, `chessdb-exec =0.5.0`, and `chessdb-conformance =0.5.0` across the main crate and all qualification sub-crates, preserving single nominal `Board96`/`ChessDB` type identity, pure-Rust MIT dependencies, and Rust 1.88 MSRV.
- Verified exact crates.io archive SHA-256 checksums and VCS source revisions in `docs/provenance/locked-dependencies.json`.

### Native SI5 Traversal, Query & Export Convergence
- Recovered and expanded the public query golden suite (`tests/public_query_golden.rs`) covering ordered IDs, paged resume, variation witnesses, annotations, Chess960 `geometry.si5`, reached corruption, and deterministic cancellation.
- Adopted `gigachess 0.6.0` `Board::play_fast_event_independent` on non-cache replay paths in `src/codec.rs`, combined with direct single-byte `Cursor::byte`, guarded `followed_by_variation()` suffix lookahead, and `parent_valid` state tracking without unconditional 232-byte `Option<State>` writes.
- Optimized owned logical record construction in `src/logical_reader.rs` by reusing the `lines` stack in `Scratch`, skipping `attach()` when comment spans are empty, skipping `normalize()` on variation-free games, guarding empty tag lookups, and using a fixed `EXTRA_RATINGS` constant array.
- Adopted `chessdb-exec 0.5.0` zero-copy event advancement (`MainlineKernelState::advance_event`, `ReplayState::observe_mainline_id_board_and_stop` + `advance_event`, and `residual_mainline_kernel()` / `evaluate_metadata_prefix()` for `Metadata AND Board` conjunctions), eliminating per-ply 96-byte `before: Board` copies on mainline ID queries while preserving typed `MainlineKernel::Material` dispatch.
- Integrated metadata/date count specialization (`RowView::packed_date::<EVENT>()`, `direct_date_field_count::<EVENT>()`, `direct_metadata_count()`) and cancellation-preserving unrestricted opening count (`contains_with_continuation_poll5`).
- Evaluated and withdrew `ExactPositionProbe` on shallow/uncertified exact and opening loops and an extra `!FACTS` branch in `scan_control` after paired profiling showed regressions.

### Measured Improvements & Qualification Summary
- **Unprepared version-to-version queries (30 paired blocks vs. `0.2.0`):** 10/10 workloads improved at 25K SI5 (`exact_count` −22.4%, `date_opening_count` −18.1%, `opening_count` −16.6%, `elo_count` −13.2%, `opening_statistics` −8.4%); 9–15% faster on position/opening workloads on Rich 1K (preserving a `+1.0 µs` / `1.053×` cell on 0-match Rich `date_opening_count`).
- **Checked SI5 body traversal (vs. `0.2.0`, exact physical + owned oracle parity):** 8.5–18.5% faster across 25K, 100K, and 1M tiers (measured directly at 1M: −8.8% owned mainline, −14.7% fast mainline, −8.5% full tree; 3.51× faster open+headers and 5.83× lower full-tree peak RSS than official SCID).
- **SI4 staged export (30 paired blocks):** −18.5% faster on 25K plain copy (`392.4 ms` vs. `481.0 ms`), −11.3% faster on Rich 1K copy (`126.3 ms` vs. `142.7 ms`).
- **Prepared exploration & scale:** 5.73×–5.91× interactive speedup on 1M SI5 (`2.93 s` prepared sequence vs. `16.81 s` ordinary on dense root, `110.6 MiB` peak RSS); 5M (`333.5M` moves, `453 MiB` RSS) and 10M (`666.6M` moves, `902 MiB` RSS) exhaustive canonical stream parity against official SCID; 6-platform archive, consumer, and interchange verification plus Rust 1.88 MSRV.

### Release Engineering & Deferred Scope
- Generalized `scripts/release/staged_registry.py` and the release/qualification workflows into version-agnostic, tag-validated (`vX.Y.Z`) workflows with non-publishing rehearsal, Rust 1.88 MSRV checks, pinned Cargo 1.97.1 packaging, exact archive SHA-256 verification, optional crates.io Trusted Publishing (OIDC), and safe idempotent retries.
- **Explicitly deferred:** fresh SI5 creation, existing-database mutation/deletion/compaction, persistent sidecar indexes, standalone CLI, further 0.4.0 borrowed-projection / role-hinted replay convergence, and deeper PgnVault 0.2.0 shared PGN writer integration.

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
