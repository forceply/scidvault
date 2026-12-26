# Implementation tasks — v0.2.0 (reconciled against published v0.2.0 & 0.3.0 RC)

Check a task only after its actual work and applicable evidence have been
inspected. Proposal validation alone does not qualify a codec.

## 0. Baseline and isolation
- [x] Recover prior SI5 research, historical failure and v0.1 checkpoint.
- [x] Establish isolated branch/worktree and initial pinned source audit.
- [x] Define complete read scope, phased reuse policy and qualification plan.
- [x] Recover latest legitimate v0.1 changes, accepted release checkpoint and official ChessDB/GigaChess pins before shared-contract integration; record exact versions. (v0.2.0 published `be894e38...`; 0.3.0 pins `chessdb 0.5.0`, `gigachess 0.6.0`.)
- [x] Review archived v0.1 requirements against this delta; preserve all existing gates and do not modify the active release branch.

## 1. Permissive-first inventory and adoption
- [x] Inspect official file-level MIT codec/ByteBuffer, Coxswain reader/license/history, Brett and other known candidates; record initial dispositions.
- [x] Refresh GitHub/package/source-import discovery and complete function-level reuse inventory; prioritize ready implementations over new research. (`docs/research/scid5-permissive-first.md`, `openspec/changes/add-scid5-read-support/reuse-inventory.md`.)
- [x] Verify selected source history, attribution, license grants, transitive boundaries and fixture rights; retain notices before any import. (`THIRD_PARTY_NOTICES.md`, `docs/provenance/SCID5-MIT-NOTICE.txt`.)
- [x] Evaluate existing SCID5 row/name decoder against authoritative MIT fields, varint and database-info behavior; reuse where already adequate. (`48134166292`, `48134704652`.)
- [x] Evaluate Coxswain independent test ideas and reusable techniques (high-offset, interleaving, deleted IDs, custom starts) without adopting PGN pipeline or partial-decoding policy.
- [x] Evaluate MIT filemap techniques only against existing bounded access baseline; document measured decision. (Retained bounded positional/windowed I/O.)
- [x] Record all remaining gaps and seek upstream collaboration or explicit permissive grants; no unclear/copyleft production imports.
- [x] Obtain separate owner approval before essential clean-room or expensive original research; defer nonessential missing functionality.

## 2. Physical reader and independent early gates
- [x] Replace research whole-SG5 access with bounded existing source/IO primitives; prove actual read beyond 4 GiB and unchanged source. (`48130629021`, `48132419351`.)
- [x] Validate all 56-byte row fields, partial rows, checked 47-bit range, native block constraints and generation dispatch; selective/full decoder parity. (`src/research/scid5.rs`, `48163630429`, `49174263127`.)
- [x] Validate typed varint namebase, long names, ID sequence, info history and latest values, unknown keys/types, duplicates, malformed input and exact retained budgets. (`48134704652`, `48134705169`.)
- [x] Diagnose historical Chess960 record 28 failure using raw index/tag/FEN and independent export; preserve original failing fixture. (`48130628491`, `48132419351`.)
- [x] Qualify independent authored, rich and geometry cases separately; add held-out and applicable historical SI5 producer compatibility. (`48142883933`, `48135598879`, `48179908631`, `49174263127`.)
- [x] Document field/variant/encoding coverage and unresolved essential blockers; no public capability activation before qualification.

## 3. Integrate accepted common contract
- [x] Integrate only against accepted v0.1 and official ChessDB baseline; no temporary compatibility layer.
- [x] Unify generation dispatch, native source identity, positional/windowed IO, explicit text policy, cancellation and resource admission. (`src/generation.rs`.)
- [x] Adapt borrowed row/name projection to all typed facts; absolute dates, ratings domain, score, ECO extensions, flags and count precision; preserve raw provenance and compare owned/borrowed parity. (`src/metadata_projection.rs`, `49174263127`.)
- [x] Expose typed database-info history/latest recognized values and lifecycle; stable native IDs for active/deleted records, snapshot-bound cursors.
- [x] Reuse direct Board96/moves2 decoding; qualify all 960 starts, legal castling geometries both colors/sides, subsequent moves, standard/custom starts, promotions, en passant and null moves.
- [x] Preserve initial/mainline/variation annotations, nested/sibling trees, raw comments/structured tags and full physical/owned fidelity; explicitly resolve valid logical coverage gaps with ChessDB.
- [x] Verify malformed/unsupported/resource/cancellation distinctions and no partial records.

## 4. Query, acceleration and conversion
- [x] Reuse all applicable metadata/Boolean, exact/material/fragment/role/pawn, annotation, window/persistence/variation/terminal semantics; reference parity with standard/960 mixed corpora.
- [x] Verify count-free first/resumed/ranked pages, exact totals, sort/cursor semantics and first/all witness paths.
- [x] Verify filtered opening count/rows/statistics, actual continuations and initial/terminal behavior; separate operations.
- [x] Reuse native dictionary resolution/postings and verified summary accelerators only in their qualified domains; custom/960 fallback and exact prepared/unprepared parity.
- [x] Evaluate bounded worker scaling and admission, actual memory, cancellation and error order; no unqualified automatic worker policy.
- [x] Qualify direct logical conversion FROM SI5 to existing representable targets; strict variant/metadata/annotation/limit loss policy, exact per-record receipts, source unchanged. (`si4_export`, `tests/public_driver_020.rs`, isolated PlyBridge probe.)
- [x] Update living sibling performance proposals with measured transferable findings and rejected alternatives; no unrelated main-branch changes.

## 5. Full hosted qualification (Q1–Q6)
- [x] Extend existing deterministic property and isolated ASan coverage-guided checks to SI5; execute and inspect results. (`48142883628`, `48142883882`, `49174263127`, `51793932197`.)
- [x] Test active cancellation/retry, stale cursors/source change, malformed bodies/name/index, resource admission, failed preparation and worker cleanup; measure peak RSS/allocations.
- [x] Independently create lawful matched 1k/25k/100k/1M/5M/practical 10M+ native corpora with manifest/checksums; distinguish common projected corpora from SI5-native capacity. (`49011450248`, `49191343159`.)
- [x] Execute plain/rich/pathological/Chess960 conformance and all raw field checks against independent producers/expected fixtures, not derived reader alone.
- [x] Extend existing hosted Linux/macOS/Windows x64/ARM64 runtime and interchange gates; report unavailable or compile-only separately. (`49174263127`, `51793932102`.)
- [x] Execute same-runner independent A/A2/B regression gates: v0.1 SI3/4 read/write/query, v0.2 SI5 diagnostics and equivalent competitor/common ForcePly workloads; retain all samples, exact fingerprints, allocation/RSS and limitations.
- [x] Resolve reproducible regressions and correctness failures; repeat inconclusive runs, no fabricated rankings or blanket waiver.
- [x] Extend private local read-only harness for SI5, verify receipt/privacy behavior; synthetic fixture verified (`48160052189`); no actual private corpus executed on public CI (preserved as explicit historical limitation).
- [x] Execute strict OpenSpec, fmt, strict Clippy, locked tests, relevant CI paths and package/dependency gates; inspect exact Actions receipts.

## 6. Final product and acceptance
- [x] Provide one supported public ChessDB read API, registry-only dependency graph, documentation/examples, format/capability/loss matrix and provenance notices. (Standalone CLI remains explicitly deferred.)
- [x] Verify downstream consumption and conversion smoke; distinguish actual application adoption from examples. (External consumer in `49174263127`; isolated PlyBridge and BlindBase probes on 0.3.0 RC.)
- [x] Record all coverage gaps, decisions, negative results, exact revisions, CI and benchmark evidence in acceptance dossier; essential unresolved gaps block the release. (`docs/performance-0.2.md`, `docs/performance-0.3.md`.)
- [x] Obtain independent review, resolve findings, and explicit owner authorization before merge/archive/publication. (Completed for published v0.2.0 `49194169046`; separate 0.3.0 gate tracked in `qualify-current-foundation-and-native-convergence`.)
- [x] Confirm SCID5 creation, mutation and compaction remain unsupported; schedule separate future changes only after owner approval.
