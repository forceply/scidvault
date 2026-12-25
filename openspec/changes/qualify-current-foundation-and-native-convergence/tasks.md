# Tasks — qualify-current-foundation-and-native-convergence

## 1. Setup and OpenSpec
- [x] Read host policy (`/etc/ai-agents/AGENTS.md`, `CLEANUP.md`), repo `AGENTS.md`, `docs/performance-0.2.md`, `docs/roadmap.md`, Issue #2, research consolidation (`4c2d51e`), and independent review (`d1f1a65`).
- [x] Verify disk headroom (`ai-disk-check`) and create isolated worktree `/home/debian/worktrees/scidvault-030-convergence` on branch `feat/scidvault-030-native-convergence` from `origin/main` (`11b0cf1`).
- [x] Author and strictly validate OpenSpec change `qualify-current-foundation-and-native-convergence`.

## 2. Dependency-only ForcePly foundation upgrade
- [x] Pin exact crates.io `gigachess =0.6.0`, `chessdb =0.5.0`, `chessdb-exec =0.5.0`, `chessdb-conformance =0.5.0` and verify archive SHA-256 checksums, VCS provenance, single nominal type identity, and pure-Rust MIT tree.
- [x] Pass Rust 1.88 MSRV and stable `fmt`, strict `clippy --locked --all-targets -- -D warnings`, `test --locked`, and `cargo doc` on the dependency-only candidate.
- [x] Run hosted Stage A correctness, native codec, conformance/robustness, historical SI3, metadata, OpenSpec and small-corpus paired comparison. Independently inspected runs 51609414503 and 51609418848 (25K + rich), exact baseline `689aedfc` vs `7b76f81`; see `docs/qualification/scidvault-030-stage-a-20261225.md`.
- [ ] Complete targeted 100K/1M paired dependency-only baseline on exact Stage A code before attributing native changes; reuse the verified 25K/rich artifacts. Do not promote the small-corpus checkpoint to the final release gate.

## 3. Selective research recovery and native SI5 optimization
- [ ] Recover public golden test suite (`c8b421cc`) and expand semantic parity/cancellation/corruption assertions as needed.
- [ ] Evaluate isolated native candidates (`60d933c2` typed material, `91e79561` metadata/date count, `c2d92e03`/`8ca6d9f3` cancellation-preserving opening membership) on top of the 0.5/0.6 foundation; retain only verified winners.
- [ ] Profile post-upgrade SI5 bottlenecks (native opcode decode, checked replay, `PieceLists`, borrowed vs owned tree construction, branch restoration, demand-specialized consumers, `ExactPositionProbe`).
- [ ] Implement focused, correctness-preserving native optimizations and verify incremental paired gains against both `v0.2.0`, dependency-only, and official SCID.

## 4. Full qualification and capacity gates
- [ ] Run hosted six-platform (`linux`/`macos`/`windows` x64/ARM64), MSRV 1.88, SI3/SI4/SI5 conformance, SI4 writer/interchange/fault recovery, historical SI3/SI5, and fuzz/robustness workflows on the final candidate.
- [ ] Execute ≥30-block randomized paired benchmarks across 25K/100K/1M standard and rich corpora, 1/4 workers, cold/warm, prepared/unprepared, and record latency, CPU, RSS, allocations, and retained memory.
- [ ] Requalify targeted 5M/10M capacity gates on the final candidate using lawful corpus recipes and approved oracle harness.

## 5. Downstream consumers, reconciliation, and release engineering
- [ ] Qualify PlyBridge and BlindBase against ScidVault 0.3.0 + ChessDB 0.5.0 + GigaChess 0.6.0 in isolated temporary test copies without modifying their production branches.
- [ ] Reconcile stale historical OpenSpec checkboxes against actual accepted evidence while preserving deferred items.
- [ ] Update `Cargo.toml` (0.3.0), `Cargo.lock`, `docs/provenance/locked-dependencies.json`, `README.md`, `docs/user-guide.md`, `docs/performance-0.3.md`, `CHANGELOG.md`, and canonical ForcePly URLs.
- [ ] Generalize or replace the hardcoded 0.2.0 registry qualification and release workflows with reusable version-validated, exact-SHA nonpublishing package rehearsal and tag-triggered publication (no publish on ordinary push/PR). Verify `cargo +1.97.1 package --locked` archive + SHA-256, keep Rust 1.88 MSRV tests separate, preflight token/oidc metadata without exposing credentials, and require checksum-identical idempotent retries.
- [ ] Deliver consolidated candidate SHA, full evidence tables, deferred scope, and independent reviewer handoff without merging, tagging, or publishing.
