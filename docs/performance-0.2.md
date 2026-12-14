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

The absolute differences are approximately 1–17 microseconds, not upper bounds for other datasets. Causes are not conclusively isolated; no statistical noise waiver is claimed. Independent review and explicit release disposition remain outstanding. Earlier [benchmark history](https://github.com/forceply/scidvault/blob/1a9c56a0a83e55e1c4927086676c5d547eaebb41/docs/benchmarks/README.md) and [Phase 2 evidence](https://github.com/forceply/scidvault/blob/1a9c56a0a83e55e1c4927086676c5d547eaebb41/docs/qualification/phase2/README.md) retain their own source identities and limitations. No universal competitor speed ranking or zero-regression claim.

## Release qualification

The exact original archive passed all seven installed archive/consumer environments, native parser and lint, historical SCID3, coverage fuzz, metadata, independent reader/writer conformance, storage fault/recovery and three explorer tiers. The README revision changes documentation only and requires a refreshed package checksum. Registry availability is separate from engineering qualification.


## Final comparative diagnostics (partial results)

Run [49191343159](https://github.com/forceply/scidvault/actions/runs/49191343159), source 6d6284085dff7ca8c13cc57f1e5ea35839d8394f, official SCID revision 4a0d935680980ef135db089d7292bac18f76b1ca. Only the rich SI5 job has completed at this checkpoint. Thirty samples per measured arm, identical result digests. Median open/scan/total in milliseconds, RSS in KiB:

| Workload | ScidVault open / scan / total | SCID open / scan / total | ScidVault / SCID RSS |
|---|---:|---:|---:|
| Header | 0.0672 / 0.3476 / 0.4165 | 0.3026 / 0.2800 / 0.5864 | 2296 / 5218 |
| Owned mainline | 0.0752 / 40.3705 / 40.4488 | 0.3328 / 19.4702 / 19.8077 | 4386 / 12456 |
| Fast mainline | 0.0721 / 15.3882 / 15.4668 | 0.3225 / 1.3664 / 1.6937 | 4226 / 12456 |
| Tree | 0.0764 / 56.6132 / 56.6889 | 0.3316 / 28.6690 / 29.0040 | 4388 / 12502 |

Native header projection covers 32 scalar fields and five raw names; owned tree covers branch moves, nonempty comments and ordered NAGs. Fast mainline is validated borrowed traversal versus official GameView, not identical validation. Totals are medians of individual sums, not sums of medians. The first rich corpus results do not establish full comparative ranking. The other SI5 tiers and [legacy comparator run 49191346140](https://github.com/forceply/scidvault/actions/runs/49191346140) are in progress.
