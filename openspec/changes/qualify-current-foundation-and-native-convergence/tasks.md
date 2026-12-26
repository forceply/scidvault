# Tasks — qualify-current-foundation-and-native-convergence

## 1. Setup and OpenSpec
- [x] Read host policy (`/etc/ai-agents/AGENTS.md`, `CLEANUP.md`), repo `AGENTS.md`, `docs/performance-0.2.md`, `docs/roadmap.md`, Issue #2, research consolidation (`4c2d51e`), and independent review (`d1f1a65`).
- [x] Verify disk headroom (`ai-disk-check`) and create isolated worktree `/home/debian/worktrees/scidvault-030-convergence` on branch `feat/scidvault-030-native-convergence` from `origin/main` (`11b0cf1`).
- [x] Author and strictly validate OpenSpec change `qualify-current-foundation-and-native-convergence`.

## 2. Dependency-only ForcePly foundation upgrade
- [x] Pin exact crates.io `gigachess =0.6.0`, `chessdb =0.5.0`, `chessdb-exec =0.5.0`, `chessdb-conformance =0.5.0` and verify archive SHA-256 checksums, VCS provenance, single nominal type identity, and pure-Rust MIT tree.
- [x] Pass Rust 1.88 MSRV and stable `fmt`, strict `clippy --locked --all-targets -- -D warnings`, `test --locked`, and `cargo doc` on the dependency-only candidate (`7b76f81`).
- [x] Run hosted CI and paired benchmarks comparing the dependency-only candidate against published `v0.2.0` (`689aedfc`) across 1K, 25K, 100K, 1M, and rich tiers (runs `51609414503`, `51609418848`, `51775493076`, plus `docs/qualification/scidvault-030-stage-a-20261225.md`).

## 3. Selective research recovery and native SI5 optimization
- [x] Recover public golden test suite (`c8b421cc`) and expand semantic parity/annotation/Chess960/cancellation/corruption assertions (`be572f0`).
- [x] Evaluate isolated native candidates (`60d933c2` typed material, `91e79561` metadata/date count, `c2d92e03`/`8ca6d9f3` cancellation-preserving opening membership) on top of the 0.5/0.6 foundation and align `qualification/*` sub-crates (`be572f0`).
- [x] Profile post-upgrade SI5 bottlenecks (native opcode decode, checked replay, `PieceLists`, borrowed vs owned tree construction, branch restoration, demand-specialized consumers, `ExactPositionProbe`).
- [x] Implement focused, correctness-preserving native optimizations (`gigachess` `replay-foundation` `play_fast_event_independent`, `codec.rs` direct byte/guarded suffix/`parent_valid`, `logical_reader.rs` scratch/empty-pass guards/`EXTRA_RATINGS`, `chessdb-exec 0.5.0` `advance_event` + `residual_mainline_kernel`; withdrew regressive `ExactPositionProbe` and `!FACTS` branch) and verify incremental paired gains (`147852a`).

## 4. Full qualification and capacity gates
- [x] Run hosted six-platform (`linux`/`macos`/`windows` x64/ARM64), MSRV 1.88, SI3/SI4/SI5 conformance, SI4 writer/fault recovery, historical SI3, and fuzz/robustness workflows (Stage C `147852a`: `51793932102`, `51793932115`, `51793932120`, `51793932095`, `51793932033`, `51793932197`, `51793932111`, `51793932151`, `51793932061`; RC `72effa3`: 19/19 `51973963626`, `51973964719`, `51973964679`, `51973964678`, `51973964739`, `51978166070`, `51978473071`).
- [x] Complete final 0.3.0 RC hosted 30-block paired 25K/Rich queries (`51973963626`, `51973969327`, `51973972802`), 1K/25K/100K/1M/Rich C++ traversal (`51978151782`, `51973966824`), 25K/100K/1M prepared explorers (`51973963626`), parallel query/prepare/resources (`51978154686`, `51978157438`, `51978163450`), 6-platform interchange (`51978160408`, 14/14), and non-publishing release rehearsal (`51974003878`; publish skipped).
- [x] Requalify targeted 5M/10M bounded exhaustive native capacity gates (`51973999643`, 3/3 green) on the final RC using lawful Lichess prefixes and official SCID oracle stream parity (5M: `333.5M` moves / `453 MiB` RSS; 10M: `666.6M` moves / `902 MiB` RSS).

## 5. Downstream consumers, reconciliation, and release engineering
- [x] Qualify PlyBridge and BlindBase against ScidVault 0.3.0 + ChessDB 0.5.0 + GigaChess 0.6.0 in isolated temporary test copies without modifying their production branches.
- [x] Reconcile stale historical OpenSpec checkboxes against actual accepted evidence while preserving unexecuted private-corpus and deferred items.
- [x] Update `Cargo.toml` (0.3.0), `Cargo.lock`, `docs/provenance/locked-dependencies.json`, `README.md` (with ForcePly ecosystem links), `docs/user-guide.md`, `docs/performance-0.3.md` (final raw artifacts), `docs/roadmap.md`, and `CHANGELOG.md`.
- [x] Generalize `scripts/release/staged_registry.py`, `.github/workflows/rust-checks.yml`, `.github/workflows/scidvault-020-qualification.yml`, `.github/workflows/scidvault-020-registry-qualification.yml`, and `.github/workflows/registry-release.yml` into reusable version-validated tag-triggered workflows (no publish on push/PR; `CARGO_REGISTRY_TOKEN` org secret verified; Trusted Publishing optional).
- [ ] Obtain final independent engineering review and explicit owner authorization before merging to `main`, tagging `v0.3.0`, or publishing to crates.io.
