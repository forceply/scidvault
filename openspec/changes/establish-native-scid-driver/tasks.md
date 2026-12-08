## Foundation
- [ ] Recover coordinated revisions; synchronize with SCID and ChessDB agents.
- [ ] Audit permissive reuse per module and record attribution before importing.
- [ ] Define version/capability matrix and crate boundaries.
## Implementation
- [ ] Adapt native index/namebase/move decoding, lazy access, ChessDB/GigaChess contracts and errors.
- [ ] Qualify real SCID3 and SCID4, rich trees and annotations with independent tools.
- [ ] Adapt SCID4 writer; preflight loss, stage and independently verify new output.
- [ ] Test interruption, disk-full, cancellation, collisions and format bounds.
- [ ] Qualify native metadata, postings, streaming predicates and exact result semantics.
- [x] Research SCID5; owner deferred both read and write to subsequent milestones; preserve research and record disposition.
## Acceptance
- [ ] CLI/API docs, examples, provenance and compatibility matrix.
- [ ] Strict OpenSpec, fmt, Clippy, locked tests, paired benchmark and hosted cross-platform CI.
- [ ] Independent review, downstream handoff, explicit owner authorization before release.

## Mandatory CI and benchmarking acceptance (all unchecked until executed)
- [ ] Recover latest qualified PlyByte, CBVault, ChessDB and GigaChess revisions and development branches; inventory reusable infrastructure with provenance and evidence, justify any replacement.
- [ ] Establish separate PR correctness/regression, OpenSpec, fmt/Clippy/locked tests, native conformance, differential, fuzz/robustness, platform build/runtime, smoke bench, large corpus, independent comparative, paired regression, interchange, package and RC workflows.
- [ ] Execute native Linux/macOS/Windows x64/ARM64 where available; distinguish compile-only and unavailable runners; perform cross-platform database interchange.
- [ ] Audit corpus rights individually (Lichess, Lumbra, Gaby, historical SCID, official fixtures, Brett, synthetic); fail closed on ambiguity.
- [ ] Implement reproducible corpus manifest and builders for 1k/25k/100k/1M/5M/practical 10M+ with independent native writers, ordinary and richly annotated/pathological content, checksums and lawful artifact storage.
- [ ] Pin Brett revision and implement GUI-independent reader/writer/search/accelerator harness, provenance and instrumentation ledger; compare equivalent operations only.
- [ ] Build independent SCID, SCID vs. PC, scidtopgn executable and authored-fixture logical comparison; run cross-writer/reader and conversion validation; detect oracle omissions.
- [ ] Establish shared ForcePly ChessDB workload and logical corpus matrix across ScidVault/PlyByte/CBVault/Brett; separate intrinsic versus cross-format results and native versus PGN conversion.
- [ ] Execute all required latency/throughput/search/write/build/memory/allocation/disk/scaling benchmarks, separating construction from steady state, cold from warm; report N/A explicitly.
- [ ] Implement paired regression gate with measured A/A variability and repeat inconclusive A/B comparisons; investigate all credible regressions and record owner-approved exceptions only.
- [ ] Build local read-only qualification entry point, pinned checkout/build instructions, external corpus configuration, fingerprints, expected manifests, structured sanitized evidence and installed-app interoperability instructions; verify privacy and source immutability.
- [ ] Maintain docs/benchmarks/ reproduction, corpus manifest, driver/format matrix, workloads, exact revisions, baseline/latest/history, limitations and CI evidence links.
- [ ] Fully qualify SCID3/4 read and SCID4 creation/export; decide complete SCID5 read/write separately, reject unqualified support and isolate any deferred research.
- [ ] Execute and inspect every applicable workflow, provide exact Actions URLs, comparative reports and independent local instructions before requesting review; no script-only acceptance, archival or publication.

## Pre-integration checkpoint (not release acceptance)
- [x] Implement and execute native parser deterministic and bounded coverage-guided qualification; retain aggregate evidence.
- [x] Recover 100k metadata regression remediation, million-game prepared search and parallel resource/cancellation receipts.
- [x] Establish pinned native writer comparison, strict loss receipts and independent semantic reopen on 1k ordinary/rich fixtures.
- [x] Record selected codec history, locked dependency declarations, private local harness and current support/loss matrix.
- [x] Implement incremental writer inventory limits; hosted correctness and storage-full rerun passed.
- [x] Add 5M/10M capacity, independently compiled writer A/A/B, Scid vs. PC 4.27 cross-reader/writer and refreshed interchange jobs.
- [x] Inspect and retain Scid vs. PC, 25k writer and paired writer regression evidence; all native output parity checks passed.
- [ ] Inspect outstanding hosted capacity, refreshed comparative and interchange results and native rating coverage correction; resolve defects and retain evidence.
- [ ] Actual authorized private-corpus comparison where available; no inferred or fabricated interoperability claim.
- [ ] Official ChessDB migration, final logical coverage and capability audit, public API/CLI/package and coordinated acceptance remain separate.
See docs/qualification/v0.1-preintegration.md for exact runs, scope and limitations.
