## Provenance
Pin Brett 61cf21fa7f9a05f7031df5287e20b04741d9a7be, audit license/history of reader, writer, accelerator, tests and examples. Preserve original authorship, notices and source-to-target mapping; adapt rather than reinvent. Replace Brett UI/domain and cozy-chess with qualified ChessDB and GigaChess. scidtopgn current GPL-3.0-or-later is an external oracle only; search for other permissive revisions or libraries. No restricted corpus/ICCF assets.

## Architecture
Coordinate actual qualified ChessDB revision with active API/SCID agents. Static dispatch, borrowed/native typed records, Board96/moves2, explicit capabilities, typed errors, stable IDs, cursors, snapshot semantics, bounded streaming, no duplicate record model or text intermediate. Separate codec only if justified. Cover headers, extra tags, variations, comments, NAGs, clocks, flags, custom starts, null moves, castling, promotions, EP and explicit unsupported variants.

## Read and export
Read SI3/SN3/SG3 and SI4/SN4/SG4, validate offsets, names, IDs, metadata and deleted flags; lazy header/game loading; malformed records explicitly reported. New SI4 family export only, strict fidelity default; expose format limits including record size/count, file size, names/tags/rating bounds and encoding. Never silently truncate. Stage, verify by independent reopen, preserve sources and existing destinations, report cancellation/cleanup. Multi-file renames are not atomic: independently test interruption, durability, disk-full and collision. SCID5 needs lawful version-specific evidence. In-place edits/delete/compact deferred.

## Search and performance
Evaluate Brett CSR postings, native SCID material/home-pawn signatures, numeric metadata and streaming scans. Implement qualified shared query semantics, fail closed on unsupported operations, no false-negative pruning, exact witnesses, branch-local and inclusive-window semantics. Compare release builds against Brett and independent tools on matched 25k/100k/1M and lawful larger inputs; report cold/warm median/p95, allocations, RSS, footprint, throughput, replay and selectivity, same workers, exact results. Bounded disk and hosted CI.

## Qualification
Real SI3/4 fixtures and original synthetic cases; separate SCID/SCID vs PC and scidtopgn executable oracles, no self-roundtrip-only acceptance. Validate names/dates/rounds, annotations/variations, offsets, unsupported features, corruption, failures, cancellation, parallel determinism. Linux/macOS/Windows x64 and ARM64 where available; disclose untested targets. Independent review and downstream handoff before owner-authorized release.

## Qualification infrastructure (mandatory)
Recover the latest independently qualified revisions, including development branches, of forceply/plybyte, itshak/cbvault, itshak/chessdb and itshak/gigachess-rs. Record exact commits, successful runs, reusable workloads, corpus builders, record comparators, oracles, resource measurement, regression and aggregation utilities, interchange and packaging checks. Reuse where practical; justify deviations and factor shared dev-only tools without adding production dependencies.

Separate workflows: PR correctness/regression; strict OpenSpec; fmt/Clippy/locked tests; native format conformance; independent differential testing; parser fuzz/robustness; cross-platform build and runtime; benchmark smoke; large-corpus benchmarks; comparative benchmarks; paired regression; database interchange; Cargo package verification; release candidate qualification. Heavy suites are hosted manual/scheduled jobs with bounded resources. Linux/macOS/Windows x64/ARM64 where available; record actual execution independently from compilation. Pin dependencies, tools, runner metadata and oracle revisions. Never treat skipped or compile-only tests as native execution. No release publishing.

## Corpus contract
Investigate redistribution rights separately for Lichess Open Database, Lumbra's Gigabase, Gaby Chess Database, historical SCID databases, official SCID fixtures, Brett fixtures and original synthetic/rich annotation cases. Prefer CC0 and explicit reuse rights; quarantine unknown or restricted data. Version manifest with source URL, license evidence, immutable source version/hash, exact count, selection algorithm/seed, generation command/tool/revision, format, output hashes, logical identity and public eligibility. Deterministic 1k, 25k, 100k, 1M, 5M and practical 10M+ tiers, with tournament, online, rich annotation and pathological strata. Generate native SCID via independent writers. Use lawful downloads, caches and artifacts, not large Git blobs. Public jobs must reject non-allowlisted corpora.

## Independent oracle and baseline boundaries
Brett is a permanent pinned comparative baseline; audit upstream revision, reader, writer, accelerator, search and tests, preserve attribution. Isolate GUI-free harness; document instrumentation-only patches, do not weaken algorithms or validation. Brett-derived ScidVault and Brett are correlated, not independent correctness evidence. Use SCID, SCID vs. PC, scidtopgn executable (GPL isolated), independently authored expected records and native independent writers. Execute SCID->ScidVault, Brett->ScidVault, ScidVault->SCID, ScidVault->Brett and independently verified conversion. Compare complete logical records, flags, encoding, metadata, tree topology, annotation locations and format-specific fields, with explicit oracle omissions; self-roundtrip insufficient.

## Measurement contract
Same logical corpus, same query semantics and exact result/occurrence parity before timing. Separate intrinsic native driver results from cross-format equivalent ChessDB workloads across ScidVault, PlyByte, CBVault, Brett; direct native conversion versus PGN-mediated measured separately. Measure open, first page, random headers/games, full record decode, mainline/variation traversal, annotation decode, player/event, position/material/structural search, opening stats, accelerator build and steady-state separately, native SCID4 write, conversion throughput, RSS peak/retained, allocations count/bytes, auxiliary storage, cancellation, one/four worker and scaling. Missing or non-equivalent operations are explicit N/A with reasons. Do not compare incomplete decoding with complete decoding. Pair baseline/candidate on same machine/compiler/profile/worker counts; report cold/warm definition, raw samples, median/p95/dispersion, repetitions, environment and exact revisions. Establish workload-specific noise envelopes from repeated A/A measurements, interleave A/B, rerun inconclusive comparisons. Credible regressions block acceptance without explicit owner approval; record any exception and scope.

## Local qualification and evidence
Provide exact pinned checkout/build instructions, one reproducible entry point, external read-only corpus paths, local fingerprints, expected manifests, machine-readable results, independent application cross-reader/writer instructions and sanitized shareable summary. Keep source immutable; stage outputs separately; no private names, annotations, moves, paths, proprietary files or raw private hashes in public logs/artifacts; use opaque corpus IDs for sharing. Prefer public CI when legal. Maintain docs/benchmarks/ with reproduction, corpus manifest, driver/format matrix, workload definitions, pinned reference revisions, baseline/latest/history, limitations and CI links. Store raw measurements and human summaries with schemas, commit, run and artifact IDs. A task is complete only when its workflow actually executes and evidence is inspected. Final external review requires exact links, local instructions, comparative results and explicit blockers; no archive or publication before owner acceptance.

## ChessDB-first execution policy
ChessDB is a normal dependency and owns public semantic types, query validation,
metadata interpretation, exact position identity, material/persistence state,
and result semantics. The shared executor is the reference and default for
all qualified query shapes. Specialize only a narrowly identified, measured
bottleneck behind that same contract, after full shared validation; retain a
forced-shared comparison mode and independent exact-membership tests.
Prefer CBVault/PlyByte techniques already moved into ChessDB; reuse permissive
Brett format-specific algorithms where no qualified shared solution exists.
Do not fork the public query model. Benchmark equivalent native/shared paths,
record allocations and noise, and reject credible unapproved regressions.

## Superseding owner decision: native execution first

ChessDB owns canonical types, independently usable semantic primitives,
capability and cursor contracts, and logical interchange. ScidVault owns
native planning, index selection, pruning, replay scheduling and parallelism.
The previous shared-executor-default requirement is superseded: a generic
executor is a reference/fallback, not a mandatory production layer. Prefer
the fastest qualified native path, including direct calls to shared
primitives, without duplicating semantics. Full versus minimal ChessDB
compilation remains experimental; do not change feature defaults merely
to remove code. Compare actual linked products, same-binary A/A, rebuilt
source-identical controls and paired workload fingerprints. Any credible
regression remains open regardless of improvements elsewhere.

Score is distinct from award method, participation and termination. SI3/SI4
score 0 means unknown/missing, not proof of an ongoing or forfeited game.
Zero moves do not prove a forfeit. The native result field cannot establish
award method; report unsupported rather than infer an ordinary result.
Do not manufacture byes as playable records. Adopt the shared AwardMethod
contract only after coordinated qualification; raw source facts must
remain intact and export losses explicit.
