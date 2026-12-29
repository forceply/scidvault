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

## Exact real scale: 100k SI4/SI5 and 1M SI5

All three actual scale jobs passed at evidence commit 460baaa7a599a3cb77c9377359aa0db03043febd ([run 52581560485](https://github.com/forceply/scidvault/actions/runs/52581560485)). Raw JSON, platform, original archive/prefix SHA, official database SHA, intermediate query/export receipts and artifact SHA retained. 100k Lichess CC0 exact prefix 99,084,071 bytes, SHA256 d82413b2af91b2716545c71660c6b3610f086fe4d15a00d6407504aa6c425a94. 1M exact prefix 1,006,227,116 bytes, SHA256 2ecb80477066aafb10c27c0d9a68d6b35cf46973a38583f5a98756d91a89b8de. Official native SI5 million database 480,408,169 bytes (SG5 393,924,375; SI5 56,000,000; SN5 30,483,794). No projection, no private data. SI4/SI5 100k 3 pairs; SI5 million 2 pairs. Same host within each pair (100k SI4/million SI5 AMD EPYC7763 4-vCPU runner, 100k SI5 Intel Xeon 6975P-C 4-vCPU runner; do not compare times across hosts as equal machine evidence).

### Full-fidelity PGN workflows, median process open + write + flush

| Corpus / workflow | ScidVault+PgnVault | Official SCID 5.2 | scidtopgn0.2.0 | Native vs official | Native vs scidtopgn |
| --- | ---: | ---: | ---: | ---: | ---: |
| 100k SI4 full export | 1.728s | 2.426s | 5.328s | 1.40x | 3.08x |
| 100k SI4 selected 100 | 14.20ms | 48.46ms | 108.08ms | 3.41x | 7.61x |
| 100k SI5 full export | 1.298s | 1.756s | n/a | 1.35x | n/a |
| 100k SI5 selected 100 | 9.70ms | 85.41ms | n/a | 8.81x | n/a |
| 1M SI5 full export | 18.061s | 25.755s | n/a | 1.426x | n/a |
| 1M SI5 selected 100 | 109.14ms | 1,510.14ms | n/a | 13.84x | n/a |

Complete strict logical parity (ordered starting positions, mainline, whole tree including annotations, roster, extra tags, result) in all equal-fidelity rows and every repeat. Whitespace/PGN byte size not claimed identical. chess-scid-rw1.0.0 output remains incomplete extra tags, SI4 100k full106.31s and selected171.25ms; SI5 100k full83.50s and selected113.43ms. Body and roster parity verified, full digest mismatch; no equivalent full-output speed ranking. Excluded from million due incomplete fidelity already demonstrated.

Peak process RSS full SI4 100k 19.63 MiB native /63.46 official /29.28 scidtopgn; full SI5 100k 19.24/63.41; full SI5 million 96.61/556.49 (82.6% lower native). Million full export p95 max of two samples18.10/25.80s; raw samples retained, no inferential confidence claim. Million selected100 RSS94.55/186.02 MiB. The 13.84x whole-process selected number reflects database opening and cleanup, not 13.84x game decoding: actual internal open97.2ms vs1324.2ms, internal write+flush2.39ms vs3.14ms (1.31x); full internal write+flush17.950s vs24.133s (1.34x). 100k selected likewise includes open. Use the explicit workflows, not an unqualified export-speed or memory claim.

### Exact interactive openings and metadata, cold vs prepared

All generic and certified query paths returned the same full ordered IDs (6 targets), first 25 IDs and exact continuation maps as official, across every actual pair. Generic FEN-numbered position query timed broader public numbering semantics and bypassed native exact specialization; **do not present these raw position numbers as best native query API**. Separate Relative-numbered exact query-only run 52586078207 is in progress; official input corpus is same standard-start and memberships checked against independent official search. Opening API targets below do not depend on the generic position-query numbering choice.

SI4 100k generation certification 269.24ms (two workers, bound16MiB) and optional postings8.26ms (bound128MiB). Event exact native with postings 14.5us vs official871.2us (60.1x), unprepared11.72ms. Metadata Elo native slower; generic all count/first25 and dedicated browse count/first25 remain slower than SCID lazy-filter first page. SI5 optional legacy postings is a no-op: 100k event normal0.562ms vs official1.176ms (2.09x); million event9.974 vs9.178ms (official slightly ahead). Raw values and full ordered semantic receipts retained.

| Opening after choosing target | 100k SI4 native / official ms | 100k SI5 native / official ms | 1M SI5 native / official ms |
| --- | ---: | ---: | ---: |
| Root prepared repeat | 2.368 / 2.061 | 1.628 / 1.857 | 19.988 / 28.728 |
| e4 prepared repeat | 1.605 / 2.085 | 1.195 / 2.015 | 14.019 / 27.532 |
| Sicilian prepared repeat | 0.433 / 0.926 | 0.286 / 0.950 | 13.036 / 22.531 |
| Root cold prepare+first, ordinary native | 392.39 / 2.175 | 288.08 / 2.033 | 3973.42 / 30.716 |
| e4 cold prepare+first, ordinary native | 414.89 / 3.875 | 309.20 / 3.793 | 4154.98 / 50.289 |
| Sicilian cold prepare+first, ordinary native | 412.26 / 2.277 | 301.56 / 2.269 | 4123.93 / 29.084 |
| Root prepare+first after certified generation | 26.960 / 2.175 | 20.276 / 2.033 | 260.263 / 30.716 |
| e4 prepare+first after certified generation | 31.902 / 3.875 | 23.313 / 3.793 | 311.830 / 50.289 |
| Sicilian prepare+first after certified generation | 27.713 / 2.277 | 20.150 / 2.269 | 258.240 / 29.084 |

SI5 generation certification 190.80ms at100k, 2.786s at million (separate one-time cost). Million already-prepared repeat is 1.44x root,1.96x e4,1.73x Sicilian vs official; initial preparation loses. After generation certificate prep+first still 5–9x slower than official; including certificate is slower again. Prepared count/stats/rows repeatedly materialize matching header statistical facts; owning shared ChessDB-exec/ScidVault design could cache exact immutable aggregate within snapshot-bound prepared result (maintaining all output fields, cancellation, memory bounds, no persisted format change). Existing certified per-record bitmap could support exact active-start root summaries and rank/select once eligibility, error precedence and starting geometry are proven. No source changes or future performance claims.

## Optimized public Relative-numbered query correction

Exact query-only run 52586078207, source 271786efe262de92728b3b47a640d23af2603461. Ordinary and generation-certified native queries now use the published Relative-numbered all-window mainline exact specialization (rather than generic FEN-numbered numbering). In the standard-start games, original and corrected corpus JSON and physical database SHA256 manifests are byte-identical per size/family; the complete ordered IDs for all six labels across the original and corrected runs also exactly match. Three rotating process arms ordinary/certified/official, three pairs each at 25k/100k, same count, first25, complete ordered IDs, continuation maps. No export rerun or runtime edit.

| Corpus | Root ordinary / certified / SCID ms | e4 ordinary / certified / SCID ms | Sicilian ordinary / certified / SCID ms | Native one-time certification |
| --- | ---: | ---: | ---: | ---: |
| SI4 25k | 56.842 / .209 / .021 | 60.884 / 3.707 / .432 | 59.556 / 3.904 / .333 | 46.48ms |
| SI5 25k | 57.592 / .210 / .021 | 61.720 / 3.780 / .430 | 60.631 / 3.967 / .332 | 48.82ms |
| SI4 100k | 233.459 / .809 / .187 | 247.996 / 16.693 / 1.720 | 242.599 / 17.458 / 1.339 | 186.16ms |
| SI5 100k | 302.789 / 1.227 / .112 | 315.494 / 21.690 / 1.773 | 315.683 / 21.832 / 1.350 | 277.78ms |

Generation certification meaningfully reduces native retrieval paths but official SCID is still materially faster at these fresh position queries. These optimized native Relative values supersede generic FEN-numbered position rows for best-public-API workflow comparison. Neither warm certification nor target preparation should be advertised as cold. Original generic exact FEN mode remains a distinct broader numbering workload.

SI4 postings event exact query: 25k 4.9us native certified/postings vs official279.8us (57x) with extra postings preparation1.538ms. SI4 100k 4.9us vs1174.8us (239x on this runner) with extra postings6.175ms; previous independent host 14.5us/871.2us (60x). Only explicitly prepared legacy postings, not general query performance. SI5 event25k .146ms vs .284ms, 100k .943 vs .874; no universally superior claim.

Already target-prepared repeats still favor native e4 and Sicilian in every 25k/100k Relative run, root mixed/near-equal/slower. Exact raw samples and official prep/first measurements retained. Million Relative qualification still pending; existing million full export and prepared opening evidence unaffected.

### Final million Relative result

All five actual query-only scale jobs completed successfully, exact raw million artifact18173554827 retained. SI5 million 4-vCPU AMD EPYC7763, same exact 1,006,227,116-byte source PGN prefix SHA256 2ecb80477066aafb10c27c0d9a68d6b35cf46973a38583f5a98756d91a89b8de and **identical physical database SHA256 manifests** to prior original scale run; all six complete ordered native ID digests also identical across original generic FEN and corrected Relative runs. Two rotating process triplets, three repeat timings each. Complete ordered membership and count/first25/continuation output parity for all ordinary, certified, official samples.

| SI5 million query workflow | Native ordinary ms | Native certified ms | Official SCID ms |
| --- | ---: | ---: | ---: |
| Root exact | 3017.673 | 12.300 | 2.370 |
| e4 exact | 3157.625 | 222.782 | 22.963 |
| Sicilian exact | 3153.776 | 211.377 | 6.934 |
| Root three standalone opening operations | 11444.521 | 679.936 | 30.055 |
| e4 three standalone opening operations | 12108.606 | 871.907 | 50.901 |
| Sicilian three standalone opening operations | 11967.874 | 731.958 | 26.146 |
| Root repeated already target-prepared | 19.943 | 19.956 | 27.832 |
| e4 repeated already target-prepared | 13.992 | 14.005 | 27.067 |
| Sicilian repeated already target-prepared | 9.330 | 10.362 | 18.591 |
| Root prepare target + first result | 3947.871 | 257.495 | 29.865 |
| e4 prepare target + first result | 4151.486 | 310.295 | 49.846 |
| Sicilian prepare target + first result | 4132.471 | 254.887 | 25.345 |

Native generation certification takes separate 2.788s (median; 2.747s/2.829s), two workers, immutable generation, bounded bitmap. SI5 postings no-op. Certified root, e4, and Sicilian native still lose fresh exact position search by about 5.2x/9.7x/30.5x respectively against official. Repeated already target-prepared ordinary outputs native 1.40x/1.93x/1.99x faster (certified target repeat 1.39x/1.93x/1.79x). These are separate first/preparation/warm workflow contracts, not a universal faster database. Metadata native dedicated browse count+first25 6.44ms vs official lazy filter .00026ms, generic all32.20ms vs.00026ms, event9.75 vs8.995, Elo10.15 vs2.36ms. Query process RSS includes untimed full ordered verification, native ordinary median139.74MiB / certified140.79 vs official560.18MiB, not a query-only memory claim.

## Final disposition

All **measured** external workflows are complete: real 25k SI4/SI5, 100k SI4/SI5, 1M SI5, plus latest Brett structured SI4 25k and exact official SCID 5.2. Separate workflow revisions record corrected best native Relative exact API, and the original different generic FEN-numbered workload remains archived, not mislabelled. Every equal-fidelity export, full ordered query membership and continuation parity passed. chess-scid-rw intentionally incomplete extra tags is not admitted to full-fidelity ranking. Brett mainline structured decode count/projection is not full PGN fidelity. No runtime performance change, no package publication, no claim of absolute universal fastest. For production optimization, target safe exact active browse, native certified position per-query membership and fully immutable prepared aggregate stats through the owning library, preserving ordered error, variant and integrity obligations.
