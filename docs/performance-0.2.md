# ScidVault 0.2.0 performance and qualification

Measured source: `1a9c56a0a83e55e1c4927086676c5d547eaebb41`. [Exact archive and native qualification](https://github.com/forceply/scidvault/actions/runs/49174263127), 19/19 jobs successful. The performance comparisons below are engineering comparisons for the first public driver, not a comparison against a previous published version.

## Million-game prepared explorer

| Workload | Matches | Ordinary first ms | Ordinary sequence ms | Prepare ms | Prepared first incl. preparation ms | Prepared sequence ms | Already prepared ms | Retained bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Dense root | 1,000,000 | 10,577.775 | 21,191.344 | 3,523.362 | 3,547.467 | 3,574.062 | 51.030 | 16,777,496 |
| Sicilian e4 c5 | 115,756 | 11,019.919 | 22,096.598 | 3,668.355 | 3,681.071 | 3,692.791 | 22.910 | 2,097,432 |
| Selective player | 81,820 | 1,239.913 | 2,461.735 | 407.806 | 417.690 | 423.615 | 16.272 | 2,097,432 |

Three measured samples on the hosted million-game workload. Same native corpus, exact totals, statistics and sampled pages including alternate sorts. The physical and owned read diagnostics matched their independent oracle, accounting for missing-name normalization (1,000,000 owned normalizations). The retained bytes are not peak process RSS. Preparation is optional; do not generalize these results to arbitrary queries or external engines.

## Paired query trade-offs

Earlier integration source 6062f17 versus final registry candidate 1a9c56a0, with different integrated ChessDB versions. Thirty paired samples per tier and duplicate baseline control; result fingerprints match. Five adverse cells remain, not invalidated by green execution jobs:

| Workload | Baseline median µs | Candidate median µs | Paired latency change |
|---|---:|---:|---:|
| 25k event metadata count | 227.56 | 236.61 | +4.07% |
| 25k Elo count | 323.00 | 339.93 | +5.04% |
| Rich event metadata count | 23.19 | 36.09 | +55.40% |
| Rich Elo count | 11.38 | 12.40 | +9.63% |
| Rich date + opening count | 11.33 | 12.50 | +10.65% |

The absolute differences are approximately 1–17 microseconds, not upper bounds for other datasets. Causes are not conclusively isolated; no statistical noise waiver is claimed. The independent publication reviewer accepted all five cells as explicit 0.2.0-only limitations, without recommending additional optimization. Final exact archive acceptance remains separate. Earlier [benchmark history](https://github.com/forceply/scidvault/blob/1a9c56a0a83e55e1c4927086676c5d547eaebb41/docs/benchmarks/README.md) and [Phase 2 evidence](https://github.com/forceply/scidvault/blob/1a9c56a0a83e55e1c4927086676c5d547eaebb41/docs/qualification/phase2/README.md) retain their own source identities and limitations. No universal competitor speed ranking or zero-regression claim.

## Release qualification

The exact original archive passed all seven installed archive/consumer environments, native parser and lint, historical SCID3, coverage fuzz, metadata, independent reader/writer conformance, storage fault/recovery and three explorer tiers. The README revision changes documentation only and requires a refreshed package checksum. Registry availability is separate from engineering qualification.


## Comparative diagnostics

Run [49191343159](https://github.com/forceply/scidvault/actions/runs/49191343159), source 6d6284085dff7ca8c13cc57f1e5ea35839d8394f, official SCID revision 4a0d935680980ef135db089d7292bac18f76b1ca. Rich SI5 result: Thirty samples per measured arm, identical result digests. Median open/scan/total in milliseconds, RSS in KiB:

| Workload | ScidVault open / scan / total | SCID open / scan / total | ScidVault / SCID RSS |
|---|---:|---:|---:|
| Header | 0.0672 / 0.3476 / 0.4165 | 0.3026 / 0.2800 / 0.5864 | 2296 / 5218 |
| Owned mainline | 0.0752 / 40.3705 / 40.4488 | 0.3328 / 19.4702 / 19.8077 | 4386 / 12456 |
| Fast mainline | 0.0721 / 15.3882 / 15.4668 | 0.3225 / 1.3664 / 1.6937 | 4226 / 12456 |
| Tree | 0.0764 / 56.6132 / 56.6889 | 0.3316 / 28.6690 / 29.0040 | 4388 / 12502 |

Native header projection covers 32 scalar fields and five raw names; owned tree covers branch moves, nonempty comments and ordered NAGs. Fast mainline is validated borrowed traversal versus official GameView, not identical validation. Totals are medians of individual sums, not sums of medians. These results do not establish a universal ranking.


### SI5 ordinary 1,000-game corpus

Same run and source, alternative readers admitted after matching projected output. Thirty samples per arm; medians including opening and scan in ms. A and A2 are same-binary controls.

| Operation | ScidVault | Official SCID | QtScid |
|---|---:|---:|---:|
| Native headers | 0.66509 | 1.30820 | 1.42546 |
| Mainline | 16.11929 | 5.80107 | 27.43770 |
| Fast mainline | 7.13945 | 2.58644 | 2.61955 |
| Tree | 16.30005 | 6.17820 | 27.68268 |

Other mainline adapters: libscid 19.49493 ms, JfxChess 399.31192 ms, chess-scid-rw 985.41245 ms. Same output does not imply equal internal validation or materialization. Mainline median peak RSS KiB: ScidVault 3632, official 5166, QtScid 18548, libscid 8646, JfxChess 220430, chess-scid-rw 2902. All listed arms were admitted; no exclusions in this completed tier.

### SI4 independent Rust comparisons

[Run 49191346140](https://github.com/forceply/scidvault/actions/runs/49191346140), same source 6d628408. Seven samples, identical ordered mainline hashes and counts; median open/scan in ms.

| Games | ScidVault | scidtopgn | chess-scid-rw |
|---|---:|---:|---:|
| 1,000 | 0.1479 / 3.3799 | 0.5180 / 26.7660 | 0.2608 / 775.1706 |
| 25,000 | 3.2675 / 75.4536 | 11.3983 / 708.8027 | 5.9197 / 20,768.8054 |

Identical reported process RSS across arms prevents a meaningful memory ranking from this evidence. Full-tree and validation scope differ. The following completed larger SI5 and Brett diagnostics supersede that earlier documentation checkpoint.

### Independent disposition

Review commit b5fae753dca7ed57e77a883f89095bc689916897 (preserved in the private release evidence repository) accepts production architecture, measured prepared-explorer gains and all five residual timing findings for this version. It requires exact final archive verification before final publication acceptance. It does not establish an exhaustive statement-by-statement audit or a universal fastest-reader claim.


## Completed comparative qualification — 2026-12-14

Both comparative runs 49191343159 and 49191346140 completed successfully on source 6d6284085dff7ca8c13cc57f1e5ea35839d8394f; subsequent release changes were documentation/workflow-only. No comparator excluded in the SI5 reports. The exact published archive remains unchanged.

| SI5 corpus | Samples per arm | Operation | ScidVault total ms | Official SCID total ms |
|---|---:|---|---:|---:|
| 25K | 30 | Headers | 15.0379 | 27.3722 |
| 25K | 30 | Owned mainline | 392.5077 | 139.9715 |
| 25K | 30 | Fast mainline | 174.0807 | 59.7838 |
| 25K | 30 | Tree | 408.2188 | 150.2645 |
| 100K | 30 | Headers | 58.7686 | 115.6716 |
| 100K | 30 | Owned mainline | 1566.7357 | 567.9096 |
| 100K | 30 | Fast mainline | 686.0616 | 245.5295 |
| 100K | 30 | Tree | 1614.1748 | 605.0091 |
| 1M | 5 | Headers | 465.1222 | 1560.1327 |
| 1M | 5 | Owned mainline | 11477.3230 | 4505.6531 |
| 1M | 5 | Fast mainline | 4521.5405 | 2772.1271 |
| 1M | 5 | Tree | 11870.9014 | 4843.3546 |

1M median opening (tree arm): 62.128366 vs 1195.901961 ms. Peak process RSS KiB: 97108 vs 565768. For headers, RSS 95092 vs 181124 KiB. These are distinct operation-specific measurements.

25K SI5 alternative mainline totals: QtScid 680.5485 ms, libscid 453.3351 ms, JfxChess 2638.8123 ms and chess-scid-rw 24915.2645 ms. QtScid full tree 687.7113 ms; fast mainline 58.1138 ms; headers 27.5713 ms.

### Complete SI4 comparator suite including Brett

| Games | ScidVault open / scan ms | Brett | scidtopgn | chess-scid-rw |
|---|---:|---:|---:|---:|
| 1K | 0.1392 / 3.4001 | 1.6508 / 77.3498 | 0.5179 / 26.8726 | 0.2580 / 774.5281 |
| 25K | 3.3752 / 75.3334 | 44.9483 / 2149.2290 | 11.2103 / 707.4938 | 5.8679 / 20750.3515 |

Seven samples; ordered mainline parity and counts. Brett uses owned game trees, so these timings do not establish equal validation/materialization or indexed query performance. See [complete evidence](https://github.com/forceply/scidvault/actions/runs/49191346140).

Publication workflow 49194169046 passed. Registry archive SHA-256 be894e383d541cd87c919df65ccaeeff4857ef8318941f9fee1d5807d0e5554c verified against downloaded crate and registry metadata. This report is a post-publication GitHub documentation update, not a modification of the released archive.
