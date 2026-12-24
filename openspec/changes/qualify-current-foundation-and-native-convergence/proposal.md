# ScidVault 0.3.0 — Qualify Current ForcePly Foundation and Native Performance Convergence

## Why
Published ScidVault 0.2.0 (`v0.2.0`, source `689aedfc2c05d72fe569c0195e309b586d9c8fd4`) pins `gigachess =0.5.1` and `chessdb`/`chessdb-exec`/`chessdb-conformance =0.4.0`. Published ForcePly foundations have advanced to `gigachess =0.6.0` and `chessdb`/`chessdb-exec`/`chessdb-conformance =0.5.0`, bringing irreversible reachability epoch pruning, additive post-move event SPI, typed mainline material kernels, and consolidated annotation query foundations. Meanwhile, ScidVault 0.2.0 still exhibits a substantial SI5 traversal gap against official native SCID on 1M games (11.48s vs 4.51s owned mainline; 4.52s vs 2.77s fast mainline; 11.87s vs 4.84s full tree), and earlier isolated research candidates (metadata/date count remediation, cancellation-preserving opening membership, typed material dispatch, and public query goldens) remain unintegrated.

## What changes
- **Exact foundation upgrade (dependency-only checkpoint first):** Adopt published crates.io `gigachess =0.6.0`, `chessdb =0.5.0`, `chessdb-exec =0.5.0`, and `chessdb-conformance =0.5.0` with verified archive SHA-256 checksums, exact VCS provenance, pure-Rust MIT dependency graph, single nominal type identity, and Rust 1.88 MSRV preservation.
- **Selective research recovery:** Re-evaluate and selectively adopt independently admissible isolated patches (`91e79561001cc8c2c3e04945a12839786ad946ad` metadata/date count, `c2d92e03ceff1a9c57e2f4344950f9eb53f5e62f` / `8ca6d9f38fe402e15467945db319c7e6095d5059` cancellation-preserving opening membership, `60d933c213d32ebaeffce1fe021cba44fdc03821` typed material dispatch, `c8b421cc55bf9afe0289d3d708f0b1067a2b76b4` public query goldens), retaining only changes with verified correctness and net benefit without adverse controls.
- **Evidence-driven SI5 native optimization:** Profile and optimize post-upgrade native opcode-to-board decoding, checked replay, `PieceLists` maintenance, borrowed vs owned record/tree construction, variation/branch restoration, and shared demand-specialized event/position consumers while preserving direct native access, full legality validation, Board96/moves2, custom starts/Chess960, annotations, cancellation, and prepared explorer performance.
- **Full qualification, consumer verification, and release engineering:** Execute hosted six-platform/MSRV/conformance/fuzz/interchange CI, paired 25K/100K/1M benchmarks against published `v0.2.0` and official SCID (≥30 randomized blocks for final ordinary claims), targeted 5M/10M capacity gates, downstream PlyBridge and BlindBase compatibility checks (without migrating their production branches), OpenSpec historical reconciliation, accurate 0.3.0 docs/benchmarks/provenance, and a reusable version-validated tag-triggered publishing workflow.

## Provenance and clean-room boundary
- Strictly Room 2: no access to restricted Room 1, comparator implementation source, or incompatible code.
- Only published crates.io dependencies (`gigachess =0.6.0`, `chessdb =0.5.0`, `chessdb-exec =0.5.0`, `chessdb-conformance =0.5.0`), independently authored ScidVault source, admitted MIT reuse (`THIRD_PARTY_NOTICES.md`), first-party profiling, and preapproved isolated executable comparisons.
- Do not adopt the rejected historical GigaChess research revision.

## Deferred scope (non-goals for 0.3.0)
- Fresh SI5 database creation/writing (separate owner-approved proposal).
- In-place database editing, deletion, or compaction (separate crash-safe design).
- Persistent sidecar indexes or new storage formats.
- PGN intermediate conversion or per-record staged `moves2` database materialization.
- New standalone CLI or unrelated feature expansion.
- Automatic migration of PlyBridge or BlindBase production branches.
- Actual merge to `main`, release tag creation, or crates.io publication (requires independent review and explicit owner authorization).
