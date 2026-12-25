# Design — ScidVault 0.3.0 Native Convergence and Release Engineering

## 1. Staged Architecture and Attribution
1. **Stage A — Dependency-only baseline:** Upgrade `Cargo.toml`, `Cargo.lock`, and `docs/provenance/locked-dependencies.json` to exact registry `gigachess =0.6.0` (`3b09ff07...`, git `a3059a2fa81316e9c7fec5fb15c30c68adf66e0c`) and `chessdb`/`chessdb-exec`/`chessdb-conformance =0.5.0` (`24e2f57d...`, `7fd47a94...`, `1ef69a87...`, git `2a74b52f05875c183d76fad8fdcc6e0647fd59b0`). Benchmark separately against published `v0.2.0` (`689aedfc2c05d72fe569c0195e309b586d9c8fd4`) before applying native changes.
2. **Stage B — Selective research recovery:** Evaluate isolated native patches one at a time on top of Stage A:
   - `c8b421cc55bf9afe0289d3d708f0b1067a2b76b4`: public golden semantic tests for material, variations, witnesses, prepared reads, reached corruption, and cancellation.
   - `60d933c213d32ebaeffce1fe021cba44fdc03821`: typed `MainlineKernel::Material` dispatch and `advance_event` integration where `chessdb-exec 0.5.0` supports it.
   - `91e79561001cc8c2c3e04945a12839786ad946ad`: `direct_date_field_count::<EVENT>` and `direct_metadata_count` for IDs-only metadata totals.
   - `c2d92e03ceff1a9c57e2f4344950f9eb53f5e62f` / `8ca6d9f38fe402e15467945db319c7e6095d5059`: cancellation-preserving `contains_with_continuation_poll5` for `Expr::True` opening counts.
   Withdraw any patch whose paired measurements show adverse controls or unjustifiable complexity.
3. **Stage C — Post-upgrade SI5 native optimization:** Profile actual bottlenecks after Stage A/B on standard and rich SI5 corpora, targeting:
   - Direct native opcode-to-board decode and checked replay (`src/codec.rs`), including `PieceLists` slot maintenance, capture/castling/ep handling, and avoiding redundant `Board96` copies, `followed_by_variation()` re-scans, and duplicate move re-validation in `logical_reader` / traversal consumers.
   - Fused or zero-re-replay owned mainline/tree materialization (`src/logical_reader.rs`, `src/source5.rs`) and reusable scratch buffers without weakening validation or fidelity.
   - `ExactPositionProbe` / irreversible reachability epoch pruning and `advance_event` from `chessdb-exec 0.5.0` where verified beneficial and preserving full suffix validation on uncertified records.
   - Preserving direct native access, source immutability, bounded memory/RSS, prepared explorer speed, custom starts, Chess960, malformed-input rejection, and deterministic cancellation.

## 2. Measurable Acceptance Gates
- **G1 — Foundation & Provenance:** Exact registry versions (`gigachess =0.6.0`, `chessdb`/`chessdb-exec`/`chessdb-conformance =0.5.0`), verified SHA-256 checksums, single nominal type identity, pure-Rust MIT/permissive tree, updated notices and `locked-dependencies.json`.
- **G2 — Correctness & Conformance:** SI3/SI4/SI5 read and logical conformance, fresh SI4 writer/interchange/fault recovery, historical SI3/SI5 fixtures, rich annotations/variations, custom FEN/Chess960, invalid/malformed inputs, cancellation/resource bounds, and complete ordered ID/page/resume/witness/continuation parity (not counts alone).
- **G3 — Cross-Platform, MSRV & Hygiene:** Linux/macOS/Windows x64/ARM64 hosted checks, Rust 1.88 MSRV, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, rustdoc `-D warnings`, fuzz/robustness, and `openspec validate --all --strict`.
- **G4 — Paired Performance & Attribution:** Same-runner paired A/A2/B comparisons with ≥30 randomized blocks for final ordinary claims across 25K/100K/1M standard and rich corpora, separating published `v0.2.0`, Stage A dependency-only, and final optimized candidate; cold open vs warm repeated queries, 1/4 workers, prepared vs unprepared, CPU/RSS/allocations/retained bytes. Honest separation of equivalent vs diagnostic comparator cells against official SCID.
- **G5 — Large-Scale Capacity:** Targeted 5M/10M SI5/SI4 capacity re-qualification on the final candidate using lawful corpus recipes and approved oracle harness, preserving low peak RSS and exact semantic parity.
- **G6 — Downstream Consumers:** Local qualification of PlyBridge and BlindBase against the new ScidVault 0.3.0 / ChessDB 0.5.0 / GigaChess 0.6.0 foundation in isolated temporary workspaces without mutating their production branches.
- **G7 — Release Engineering:** Reconciled OpenSpec checkboxes, updated README/user-guide/CHANGELOG/benchmark docs with exact 0.3.0 claims, verified `cargo package --locked` archive and SHA-256, and reusable version-validated tag-triggered `.github/workflows/registry-release.yml` (no publish on push/PR).

## 3. Residual Gap Policy
If official SCID parity is not reached on every diagnostic or equivalent cell within a bounded optimization pass, retain exact measurements, explain verified root causes, record rejected alternatives, and propose concrete 0.4.0 follow-ups without weakening validation contracts.

## 4. Execution checkpoint and bounded completion
Stage A small-corpus paired data and exact historical anchors are recorded in `docs/qualification/scidvault-030-stage-a-20261225.md`. Do not rerun those cells just to obtain a new timestamp. Complete missing targeted 100K/1M foundation attribution, prioritize selective recovery in isolated candidates, and perform one bounded profiling-led pass at SI5 traversal. If the measured diagnostic gap persists, record root causes and a 0.4.0 follow-up under the residual-gap policy. Retain the final paired and capacity gates; if a capacity run is genuinely infeasible, capture the exact resource limit and seek explicit owner disposition rather than silently marking it complete.
