# Independent follow-up 02 — owner authorization and projection audit

Owner authorized isolated ChessDB research via chat; relayed on issue #2 comment 7714142474. Scope restricted to cleared exact 0c993c1 runtime and conditional isolated 62bbc4c adapter, with provenance receipt before acceptance. Published ScidVault 689aedfc and GigaChess 0.5.1 controls, distinct A/A2/B/R, no merge/publication or experimental GigaChess import. Implementation belongs to Agent 4. No new source candidate submitted at review cutoff.

## Independent official projection recomputation

Closed the earlier limitation of not independently recomputing sanitized official projection rows. Run 49371961960, artifacts 16800677465 (25K), 16801375317 (rich). Exact matching records/moves/comment/NAG/variation counts and projected digests across A/A2/official in all eight cells; all exit status zero. See independent-projection-recompute.json for file hashes, scopes, per-arm medians/p95, and five round-specific ratios. Only approved sanitized JSON read. No implementation/logs/comparator materials accessed.

Important statistical limitation: each arm has 30 samples clustered in five rounds of six observations, not 30 independent randomized paired blocks. Report descriptive median of round-median ratios, no artificial narrow bootstrap interval treating samples as independent. No equivalent search conclusion. Fresh processes, warmed filesystem, initialization in open time, launch excluded.

| Corpus | Projection | ScidVault total ms | Official total ms | Median round ratio A/official |
|---|---|---:|---:|---:|
| 25K | header | 14.687 | 27.725 | .531 |
| 25K | owned mainline | 378.106 | 124.026 | 3.045 |
| 25K | fast mainline | 146.237 | 61.106 | 2.386 |
| 25K | tree | 389.553 | 132.780 | 2.942 |
| rich | header | .437 | .623 | .704 |
| rich | owned mainline | 42.376 | 20.701 | 2.044 |
| rich | fast mainline | 16.324 | 1.957 | 8.332 |
| rich | tree | 57.382 | 29.092 | 1.966 |

Header total advantage is initialization-dependent: within-round median scan-only ratios 1.218 (25K), 1.242 (rich), i.e. scan slower despite lower total. Fast-mainline comparison has unequal validation scope; other projection cells likewise not matched end-to-end search. Do not interpret projection ratios as target performance ratios. Recommend authorized comparator operator provide exact workload/validation/initialization equivalence, separate open and scan, complete membership evidence and >=30 independent randomized blocks. Do not weaken validation.

Comparative 49390054811 quick-independent passed; full-with-brett running at cutoff. No duplicate jobs. Overall engineering and competitive readiness HOLD; previous findings unchanged. No new independent executable build, archive verification or implementation performed.

Signed independent interim engineering reviewer, 2026-12-14.
