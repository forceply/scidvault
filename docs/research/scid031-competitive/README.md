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

## Independent SI4 25k, same real corpus

Artifact 18171086319, same immutable 2fdb7a8e comparison source, exact 25k original PGN prefix and official SI4 import. All query outputs, continuation counts, ordered IDs and strict full PGN hashes across native/official/scidtopgn matched on every pair.

| Full-fidelity PGN output | ScidVault + PgnVault | Official SCID5.2 | scidtopgn0.2.0 |
| --- | ---: | ---: | ---: |
| Full 25k games, open + actual write + flush | 349.48 ms | 463.90 ms | 1,055.80 ms |
| 100 evenly selected games, open + actual write + flush | 4.876 ms | 14.327 ms | 25.649 ms |

Native full export 1.33x vs official, 3.02x vs scidtopgn; selected 2.94x / 5.26x respectively. All three semantic digests equal, no identical whitespace claim. chess-scid-rw1.0.0 21.267 s full and 108.989 ms selected but omits extra tags; not an equal-fidelity ranking.

Unprepared SI4 root 69.86 ms vs official0.0224 ms; e4 70.72 vs0.3238, Sicilian71.01 vs0.2397. Native root prepared cold incl first read78.15ms vs0.3838 official, e4 81.01 vs0.6547, Sicilian81.14 vs0.3262. Native repeated prepared e4 0.3373 vs0.3650 ms and Sicilian0.0884 vs0.1095 ms, root0.5485 vs0.3694 ms. Native generic all/event/Elo also slower. Raw complete six query and three opening rows retained. Native driver has a public optional legacy postings preparation not used in this baseline; scale run includes it and explicit reachability certification (prep cost separate).

## Brett 0.3.5 structured projection, independent same SI4 corpus

Artifact 18172515344, run52580809248, pinned upstream tag e29a30cff2af9755c4288839c7b9aa5bc7a1e0e5, frozen independent lock 5e075105d9231d4a68d58c7b9145ce981d4f53e2b69cd4ee0818a74da0939a35. Latest Brett tag didn't ship lock, generated exactly once and retained. MIT / MIT. Five process pairs. Both drivers materialize native records, count entire tree and mainline moves, independently verify normalized ordered mainline moves for every game, 25,000 records, 1,648,722 mainline and all moves; exact mainline SHA256 1404c1e42ba4cedd8a06974ab23223d4b9d14b90dbfb5f6b360613763f17373b. Different internal representations/validation; no annotation or roster equality verified in this projection lane. Corpus lacks variations (all-move==mainline count), not a full variation-heavy comparison.

| Metric | ScidVault0.3.1 | Brett0.3.5 |
| --- | ---: | ---: |
| Warm fresh-process open median | 1.772 ms | 82.534 ms |
| Structured decode scan median | 178.245 ms | 3,150.717 ms |
| Structured decode scan p95 (5 samples) | 181.168 ms | 3,263.533 ms |
| Peak RSS median | 18.94 MiB | 34.11 MiB |
| Extra auxiliary files | 0 | 0 |

Native 17.68x scan, 46.57x open; approximately45% less measured process peak RSS, same verified mainline. No claim of identical complete game record or GUI responsiveness. Latest official SCID queries are a separate comparison, not inferred from Brett decode.
