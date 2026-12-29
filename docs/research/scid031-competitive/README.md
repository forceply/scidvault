# External comparisons: ScidVault 0.3.1, preliminary exact SI5 25k

Source 2fdb7a8eb7ca0c10b8c9706492f3761d86c534b6; run 52578827651; artifact 18168898121. The archived result and all corpus/platform identifiers are included in this directory. Exact 25,000-game Lichess November 2015 CC0 prefix, 25,219,261 original PGN bytes, prefix SHA256 4684ad0803ef451b363e61b4900df16495f20dbb490aa13ac77e3ea9df90bcdf. Official SCID 5.2.202603 created the immutable 12,132,314-byte SI5 database. Registry ScidVault0.3.1 + PgnVault0.4.1, official GPL SCID5.2, external GPL chess-scid-rw1.0.0. No downstream or runtime changes.

## Exact output export (three rotating fresh process pairs)
| Workflow | Native | Official SCID | Native speedup |
| --- | ---: | ---: | ---: |
| Full export, process-open-write-flush | 452.84 ms | 594.18 ms | 1.31x |
| Selected 100 evenly spaced games, process-open-write-flush | 6.37 ms | 28.47 ms | 4.47x |
| Full export internal write+flush | 448.44 ms | 567.93 ms | 1.27x |
| Selected 100 internal write+flush | 2.45 ms | 3.29 ms | 1.34x |

Full export actual median process peak RSS 18.59 MiB native, 22.81 MiB official. Database-open median approximately 2.48 ms native versus 17.95 ms official (7.2x), so selected end-to-end gain includes faster startup; open handle writing alone smaller gain. Exact order, mainline, complete bodies/annotations/variations, roster, extra tags, results and starting board semantic digests equal for all full and selected pairs. PGN whitespace is not claimed byte-identical. chess-scid-rw takes 26.18 s full and 119.24 ms selected, but omits extra tags (body+roster match, full strict digest mismatch); not a full-fidelity performance ranking.

## Real query: honest limits
Median of three process medians, seven repeated operations per process. Full ordered physical IDs hash matched all three pairs for all six cases; complete continuation histograms, count and first 25 IDs matched. No OS-cold guarantee. Official fresh filters use own native search/tree statistics; native ordinary opening separately invokes public count/statistics/rows, and the more efficient actual prepared workflow is shown separately. Times milliseconds.

| Workflow | Native | Official |
| --- | ---: | ---: |
| All count + first 25 IDs, generic query | 0.764 | 0.00017 |
| Event exact | 0.243 | 0.218 |
| Elo white >=2500 | 0.260 | 0.0265 |
| Root position | 88.992 | 0.0295 |
| e4 position | 90.002 | 0.390 |
| Sicilian position | 90.336 | 0.321 |
| Root opening 3 standalone operations | 293.797 | 0.523 |
| e4 opening 3 standalone operations | 304.111 | 0.887 |
| Sicilian opening 3 standalone operations | 304.729 | 0.506 |
| Root prepare + first complete opening read | 100.792 | 0.486 |
| e4 prepare + first complete opening read | 104.662 | 0.811 |
| Sicilian prepare + first complete opening read | 104.164 | 0.417 |
| Root prepared repeat | 0.601 | 0.479 |
| e4 prepared repeat | 0.370 | 0.489 |
| Sicilian prepared repeat | 0.091 | 0.145 |

Preparation cost quantified, not hidden. Official root/all specialized/lazy filters and indexed metadata avoid scanning equivalent broad records in this corpus; ScidVault still evaluates every active-state row for generic all and ordered metadata queries, and default untrusted exact search validates suffix integrity even if root already matches. Existing ScidVault explicit generation-bound immutable reachability certification can allow prefix/candidate pruning only after verification; it is being benchmarked separately, including its admission cost, with optional SI4 postings. Safe optimization opportunities in the owning driver: fast active count and direct ordered browsing under proven index invariants, leveraging a single prepared explorer instead of 3 replays, certified root and opening prefix membership with exact variant/start/deleted/invalid semantics and bounded memory. Do not discard corruption checks or promise a speedup before actual qualification. No universal superiority claim.

Remaining: SI4 25k, 100k SI4/SI5 and 1M SI5, separate Brett structured decode, and explicit generation certification. This is preliminary evidence, not a production or marketing release gate.
