## Foundation
- [x] Recover coordinated revisions; synchronize with SCID and ChessDB agents. (Accepted in v0.2.0 `49174263127`; upgraded in 0.3.0 RC.)
- [x] Audit permissive reuse per module and record attribution before importing. (`THIRD_PARTY_NOTICES.md`, `docs/provenance/brett-scid.md`, `docs/provenance/locked-dependencies.json`.)
- [x] Define version/capability matrix and crate boundaries. (`README.md`, `docs/user-guide.md`.)
## Implementation
- [x] Adapt native index/namebase/move decoding, lazy access, ChessDB/GigaChess contracts and errors.
- [x] Qualify real SCID3 and SCID4, rich trees and annotations with independent tools. (Hosted conformance & historical SCID3 runs `48101825651`, `48101825816`, `49174263127`, `51793932120`, `51793932095`.)
- [x] Adapt SCID4 writer; preflight loss, stage and independently verify new output. (`si4_export`, runs `48101825651`, `48102639907`, `51793932120`.)
- [x] Test interruption, disk-full, cancellation, collisions and format bounds. (`writer-faults.yml` runs `48101825741`, `49174263127`, `51793932111`.)
- [x] Qualify native metadata, postings, streaming predicates and exact result semantics. (Runs `49174263127`, `51793932151`, `tests/public_driver_020.rs`, `tests/public_query_golden.rs`.)
- [x] Research SCID5; owner deferred both read and write to subsequent milestones; preserve research and record disposition. (SI5 read later activated in v0.2.0; SI5 write remains deferred.)
## Acceptance
- [x] API docs, examples, provenance and compatibility matrix. (Standalone CLI explicitly deferred to separate proposal.)
- [x] Strict OpenSpec, fmt, Clippy, locked tests, paired benchmark and hosted cross-platform CI. (v0.2.0 `49174263127`; 0.3.0 RC in progress.)
- [x] Independent review, downstream handoff, explicit owner authorization before release. (Completed for v0.2.0 `v0.2.0`; 0.3.0 RC awaiting independent review.)

## Mandatory CI and benchmarking acceptance (reconciled against accepted evidence)
- [x] Recover latest qualified PlyByte, CBVault, ChessDB and GigaChess revisions and development branches; inventory reusable infrastructure with provenance and evidence, justify any replacement.
- [x] Establish separate PR correctness/regression, OpenSpec, fmt/Clippy/locked tests, native conformance, differential, fuzz/robustness, platform build/runtime, smoke bench, large corpus, independent comparative, paired regression, interchange, package and RC workflows.
- [x] Execute native Linux/macOS/Windows x64/ARM64 where available; distinguish compile-only and unavailable runners; perform cross-platform database interchange. (Runs `49174263127`, `51793932102`.)
- [x] Audit corpus rights individually (Lichess, Lumbra, Gaby, historical SCID, official fixtures, Brett, synthetic); fail closed on ambiguity. (`docs/benchmarks/corpus-rights.md`.)
- [x] Implement reproducible corpus manifest and builders for 1k/25k/100k/1M/5M/practical 10M+ with independent native writers, ordinary and richly annotated/pathological content, checksums and lawful artifact storage.
- [x] Pin Brett revision and implement GUI-independent reader/writer/search/accelerator harness, provenance and instrumentation ledger; compare equivalent operations only. (Run `49191346140`.)
- [x] Build independent SCID, SCID vs. PC, scidtopgn executable and authored-fixture logical comparison; run cross-writer/reader and conversion validation; detect oracle omissions. (Runs `48102639907`, `49191343159`, `49191346140`.)
- [x] Establish shared ForcePly ChessDB workload and logical corpus matrix across ScidVault/PlyByte/CBVault/Brett; separate intrinsic versus cross-format results and native versus PGN conversion. (`docs/qualification/cross-library-performance-ledger.md`.)
- [x] Execute all required latency/throughput/search/write/build/memory/allocation/disk/scaling benchmarks, separating construction from steady state, cold from warm; report N/A explicitly. (`docs/performance-0.2.md`, `docs/performance-0.3.md`.)
- [x] Implement paired regression gate with measured A/A variability and repeat inconclusive A/B comparisons; investigate all credible regressions and record owner-approved exceptions only.
- [x] Build local read-only qualification entry point, pinned checkout/build instructions, external corpus configuration, fingerprints, expected manifests, structured sanitized evidence and installed-app interoperability instructions; verify privacy and source immutability. (`examples/private_qualification.rs`, `scripts/local/qualify.py`, run `48160052189`.)
- [x] Maintain docs/benchmarks/ reproduction, corpus manifest, driver/format matrix, workloads, exact revisions, baseline/latest/history, limitations and CI evidence links.
- [x] Fully qualify SCID3/4 read and SCID4 creation/export; decide complete SCID5 read/write separately, reject unqualified support and isolate any deferred research. (SI5 read qualified in v0.2.0; SI5 write remains deferred.)
- [x] Execute and inspect every applicable workflow, provide exact Actions URLs, comparative reports and independent local instructions before requesting review; no script-only acceptance, archival or publication.

## Pre-integration checkpoint (reconciled)
- [x] Implement and execute native parser deterministic and bounded coverage-guided qualification; retain aggregate evidence.
- [x] Recover 100k metadata regression remediation, million-game prepared search and parallel resource/cancellation receipts.
- [x] Establish pinned native writer comparison, strict loss receipts and independent semantic reopen on 1k ordinary/rich fixtures.
- [x] Record selected codec history, locked dependency declarations, private local harness and current support/loss matrix.
- [x] Implement incremental writer inventory limits; hosted correctness and storage-full rerun passed.
- [x] Add 5M/10M capacity, independently compiled writer A/A/B, Scid vs. PC 4.27 cross-reader/writer and refreshed interchange jobs.
- [x] Inspect and retain Scid vs. PC, 25k writer and paired writer regression evidence; all native output parity checks passed.
- [x] Inspect outstanding hosted capacity, refreshed comparative and interchange results and native rating coverage correction; resolve defects and retain evidence. (SI4 10M run `48403643371`, SI5 10M run `49011450248`, comparative runs `49191343159` and `49191346140`.)
- [ ] Actual authorized private-corpus comparison where available; no inferred or fabricated interoperability claim. (Explicit historical limitation: no private corpus executed on public CI.)
- [x] Official ChessDB migration, final logical coverage and capability audit, public API/package and coordinated acceptance completed for v0.2.0 (`49174263127`, `49194169046`); standalone CLI remains deferred.
See docs/qualification/v0.1-preintegration.md and docs/performance-0.2.md for exact runs, scope and limitations.
