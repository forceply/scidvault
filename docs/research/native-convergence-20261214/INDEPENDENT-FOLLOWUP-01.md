# Independent follow-up — completed 25K controls and provenance disposition

Supersedes only the pending-status and provenance sections of review 14d51284c4906b829d6359d03fdae447703df0a2. All other findings and overall HOLD remain. Reviewed issue #2 through new independent provenance comment 7714004147.

## Hosted results
Both formerly pending runs completed SUCCESS, 30 blocks each, 90 rows each, identical A/A2 executable SHA and exact query fingerprints within run. Corpus .si5/.sn5/.sg5 SHA identities identical across both 25K runs. Consolidated B binary SHA 2b1bdba1781d4889f3daa20a0cf8fa2e232dce548dd69b866954ec0b55512eaa is identical to isolated A/A2, strengthening attribution (no cross-run absolute latency inference).
- 49390053483 f70e963 vs 689aedfc, 25K artifact 16808918338, hosted archive digest sha256:cc4b0d4a0fc5e89ceba83ced2bc188787380ca71107d7cc91cf1040d756e45d2.
- 49391215097 c209d7e vs f70e963, 25K artifact 16809293273, hosted archive digest sha256:3fc1e5e1d5eb7c59cbeeb0c8e1f255c64ece58b1b218358bc207ea6e36efdc7e.
- 49390054811 comparative quick-independent job passed; full-with-brett still running at cutoff. No comparator logs/artifacts opened.

Raw JSON downloaded only from named native-query artifacts into reviewer evidence directory. Independent 10k bootstrap (seed 42026), median B/A, p95 and A/A2 for all ten workloads per run, raw file hashes, exact binaries and source identities in independent-followup-25000.json. Hosted ZIP digests reported by API, not independently verified archive bytes.

## Dispositions and new observations

**Consolidated f70e963 HOLD confirmed.** 25K opening count ratio 1.024088 [1.003265,1.084714]; Elo .850635 [.807447,.902165]. Other eight B/A CIs include parity. A/A2 opening count 1.019396 [.985779,1.046021]; several broad intervals (e.g. first page and date) indicate unstable runner conditions, not proof of no regression. Stratified descriptive medians for opening count: B after A (16 blocks) 1.010176; B before A (14) 1.082174. Require fresh balanced block order and explicit timing drift analysis. Rich adverse controls from previous report remain.

**Isolated c209d7e HOLD confirmed.** 25K opening count .903706 [.900366,.906331] (9.6294% lower latency), rich .748041 (25.1959% lower). New 25K exact count 1.006031 [1.002416,1.008264] and opening statistics 1.008722 [1.006894,1.010938] adverse; A/A2 respective .1.000411 and 1.000217, both CIs cross parity. Opening first .933291 [.915225,.996824], exact first .985523 [.954772,.998564], event-date .983924 [.965990,.999019], date-opening .997116 [.994982,.997976]. Metadata/date/Elo intervals cross parity in 25K. Rich metadata/Elo/date-opening adverse findings remain. Isolated opening count stable in both order strata (B after A .904051, B before A .903306); exact-count and opening-statistics adverse point estimates persist in both strata. Descriptive subgroups, not new inferential gates. Correctness/cancellation concern remains open.

**Additional harness limitation:** examples/scid5_query_bench.rs includes driver source by path, uses warmed exact-count followed by a fixed sequence of ten query timings per process. Randomization is executable arm order, not workload order; changed earlier work may influence subsequent cells via cache/frequency/thermal state. Exact-count timed before changed opening count, so that particular adverse control cannot be dismissed as an effect of the earlier timed opening call. Recommend preserve existing mixed-sequence diagnostic, additionally independently timed per-workload runs with balanced arm order (six permutations each five times), randomized/counterbalanced query sequence or workload-specific processes, identical warmup, exact workload repetitions and runner resource metadata. Add public exported API consumer benchmark, complete ordered IDs and pages/resume outside timed sink. Do not interpret unchanged-cell regressions as demonstrated codegen causality. Existing fingerprint includes counts, first rows/IDs, continuations and has-next booleans; not full memberships or cursor/resume coverage.

## Provenance updated independently of engineering acceptance
Separate authorized provenance review posted issue #2 comment 7714004147; private dossier edfe6bf6e63c461b35272b6d6950ca7998ad3b30 manifest SHA256 6b43e1a700fefc2195068a448f2b5002b3d714974246826502958446e0dd8391. Rely on sanitized disposition only, no restricted materials accessed.
- ChessDB 0c993c1b63f74113b42f4362b8f23f91163e34bc: CLEARED shared runtime scope only. Engineering integration HOLD until owner/coordinator authorization and isolated qualification; exact runtime source/notice/lock ledger, no comparator artifacts or later pins, registry GigaChess retained.
- Adapter 62bbc4c93d55bd08252631bb78d9803bc7bbfa71: CONDITIONALLY CLEARED only independently isolated adapter patch on approved baseline with cleared pin; no uncleared surrounding history; retain generic fallback, checked cancellation/error semantics. Separate adapter-only comparison and owner authorization.
- GigaChess 471b176b758e68e63864be7d520d960a479e86ea: HOLD even feature-disabled, independent provenance remediation and strict enabled primitive gate. No import.
Engineering review is not owner authorization. No implementation, production merge, dependency import, new CI or publication.

Overall HOLD. No equivalent official SCID search, full membership, or larger-corpus qualification established. Reviewer limits from prior report remain, including no fresh executable rebuild and no independent full registry/ZIP byte verification.
Signed independent interim engineering reviewer, 2026-12-14.

