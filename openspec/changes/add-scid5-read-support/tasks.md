# Implementation tasks — v0.2.0 (WIP)

Check a task only after its actual work and applicable evidence have been
inspected. Proposal validation alone does not qualify a codec.

## 0. Baseline and isolation
- [x] Recover prior SI5 research, historical failure and v0.1 checkpoint.
- [x] Establish isolated branch/worktree and initial pinned source audit.
- [x] Define complete read scope, phased reuse policy and qualification plan.
- [ ] Recover latest legitimate v0.1 changes, accepted release checkpoint and official ChessDB/GigaChess pins before shared-contract integration; record exact versions.
- [ ] Review archived v0.1 requirements against this delta; preserve all existing gates and do not modify the active release branch.

## 1. Permissive-first inventory and adoption
- [x] Inspect official file-level MIT codec/ByteBuffer, Coxswain reader/license/history, Brett and other known candidates; record initial dispositions.
- [ ] Refresh GitHub/package/source-import discovery and complete function-level reuse inventory; prioritize ready implementations over new research.
- [ ] Verify selected source history, attribution, license grants, transitive boundaries and fixture rights; retain notices before any import.
- [x] Evaluate existing SCID5 row/name decoder against authoritative MIT fields, varint and database-info behavior; reuse where already adequate. (48134166292, 48134704652)
- [ ] Evaluate Coxswain independent test ideas and reusable techniques (high-offset, interleaving, deleted IDs, custom starts) without adopting PGN pipeline or partial-decoding policy.
- [ ] Evaluate MIT filemap techniques only against existing bounded access baseline; document measured decision.
- [ ] Record all remaining gaps and seek upstream collaboration or explicit permissive grants; no unclear/copyleft production imports.
- [ ] Obtain separate owner approval before essential clean-room or expensive original research; defer nonessential missing functionality.

## 2. Physical reader and independent early gates
- [x] Replace research whole-SG5 access with bounded existing source/IO primitives; prove actual read beyond 4 GiB and unchanged source. (48130629021, 48132419351)
- [ ] Validate all 56-byte row fields, partial rows, checked 47-bit range, native block constraints and generation dispatch; selective/full decoder parity.
- [x] Validate typed varint namebase, long names, ID sequence, info history and latest values, unknown keys/types, duplicates, malformed input and exact retained budgets. (48134704652, 48134705169; physical scope)
- [x] Diagnose historical Chess960 record 28 failure using raw index/tag/FEN and independent export; preserve original failing fixture. (48130628491, 48132419351)
- [x] Qualify independent authored, rich and geometry cases separately; add held-out and applicable historical SI5 producer compatibility. (Physical scope: 48142883933, 48135598879; historical 5.0.2 producer rating defect documented; new edge/owned gates remain open.)
- [ ] Document field/variant/encoding coverage and unresolved essential blockers; no public capability activation.

## 3. Integrate accepted common contract
- [ ] Integrate only against accepted v0.1 and official ChessDB baseline; no temporary compatibility layer.
- [ ] Unify generation dispatch, native source identity, positional/windowed IO, explicit text policy, cancellation and resource admission.
- [ ] Adapt borrowed row/name projection to all typed facts; absolute dates, ratings domain, score, ECO extensions, flags and count precision; preserve raw provenance and compare owned/borrowed parity.
- [ ] Expose typed database-info history/latest recognized values and lifecycle; stable native IDs for active/deleted records, snapshot-bound cursors.
- [ ] Reuse direct Board96/moves2 decoding; qualify all 960 starts, legal castling geometries both colors/sides, subsequent moves, standard/custom starts, promotions, en passant and null moves.
- [ ] Preserve initial/mainline/variation annotations, nested/sibling trees, raw comments/structured tags and full physical/owned fidelity; explicitly resolve valid logical coverage gaps with ChessDB.
- [ ] Verify malformed/unsupported/resource/cancellation distinctions and no partial records.

## 4. Query, acceleration and conversion
- [ ] Reuse all applicable metadata/Boolean, exact/material/fragment/role/pawn, annotation, window/persistence/variation/terminal semantics; reference parity with standard/960 mixed corpora.
- [ ] Verify count-free first/resumed/ranked pages, exact totals, sort/cursor semantics and first/all witness paths.
- [ ] Verify filtered opening count/rows/statistics, actual continuations and initial/terminal behavior; separate operations.
- [ ] Reuse native dictionary resolution/postings and verified summary accelerators only in their qualified domains; custom/960 fallback and exact prepared/unprepared parity.
- [ ] Evaluate bounded worker scaling and admission, actual memory, cancellation and error order; no unqualified automatic worker policy.
- [ ] Qualify direct logical conversion FROM SI5 to existing representable targets; strict variant/metadata/annotation/limit loss policy, exact per-record receipts, source unchanged.
- [ ] Update living sibling performance proposals with measured transferable findings and rejected alternatives; no unrelated main-branch changes.

## 5. Full hosted qualification (Q1–Q6)
- [x] Extend existing deterministic property and isolated ASan coverage-guided checks to SI5; execute and inspect results. (48142883628, 48142883882; physical scope, further regression checks retained)
- [ ] Test active cancellation/retry, stale cursors/source change, malformed bodies/name/index, resource admission, failed preparation and worker cleanup; measure peak RSS/allocations.
- [ ] Independently create lawful matched 1k/25k/100k/1M/5M/practical 10M+ native corpora with manifest/checksums; distinguish common projected corpora from SI5-native capacity.
- [ ] Execute plain/rich/pathological/Chess960 conformance and all raw field checks against independent producers/expected fixtures, not derived reader alone.
- [ ] Extend existing hosted Linux/macOS/Windows x64/ARM64 runtime and interchange gates; report unavailable or compile-only separately.
- [ ] Execute same-runner independent A/A2/B regression gates: v0.1 SI3/4 read/write/query, v0.2 SI5 diagnostics and equivalent competitor/common ForcePly workloads; retain all samples, exact fingerprints, allocation/RSS and limitations.
- [ ] Resolve reproducible regressions and correctness failures; repeat inconclusive runs, no fabricated rankings or blanket waiver.
- [x] Extend private local read-only harness for SI5, verify receipt/privacy behavior; actual private corpus/GUI comparison only where lawful assets available and report outstanding limits. (48160052189 synthetic fixture only; no actual private corpus qualification yet.)
- [ ] Execute strict OpenSpec, fmt, strict Clippy, locked tests, relevant CI paths and package/dependency gates; inspect exact Actions receipts.

## 6. Final product and acceptance
- [ ] Provide one supported public ChessDB read API and CLI, registry-only dependency graph, documentation/examples, format/capability/loss matrix and provenance notices.
- [ ] Verify downstream consumption and conversion smoke; distinguish actual application adoption from examples.
- [ ] Record all coverage gaps, decisions, negative results, exact revisions, CI and benchmark evidence in acceptance dossier; essential unresolved gaps block the release.
- [ ] Obtain independent review, resolve findings, and explicit owner authorization before merge/archive/publication.
- [ ] Confirm SCID5 creation, mutation and compaction remain unsupported; schedule separate future changes only after owner approval.
