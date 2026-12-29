# ScidVault 0.3.1 exact decoded ply qualification

## Scope and semantics

The 0.3.0 native driver did not expose `NumberField::MainlinePlies` as an exact query predicate. 0.3.1 adds this body-backed feature in all three read families without changing the modulo-1024 `ReportedCount` contract, indexed header projection, API type identity, or existing file formats. Broad unprepared exact queries read candidate bodies and check the physical move stream plus structural suffix. There is no persistent count sidecar. Count-dependent opening selection fuses count and first occurrence/continuation; mixed board/annotation queries may need additional existing traversal passes.

## Historical exact-count candidate: actual public SI5 data (GigaChess 0.6.0)

[Hosted run 52476967651, paired-real job 162341950880](https://github.com/forceply/scidvault/actions/runs/52476967651/job/162341950880) on immutable runtime source `c7918bf0ee5d0992d42a2c26583603291d431169` versus baseline `c267f75c526c4a13979539501cde7b677bf372d6`. The source was the first 25,000 games of the public Lichess November 2015 archive (exact PGN SHA-256 `4684ad0803ef451b363e61b4900df16495f20dbb490aa13ac77e3ea9df90bcdf`), produced by the pinned official SCID executable, not a private corpus. Independent existing native and owned parity procedures verified 25,000 records, 1,648,722 mainline moves, 296,860 comments and 75,169 NAGs (owned comparison includes documented missing-name normalization). Full exact count and opening result counts matched the independently collected owned record IDs / ordinary opening-row filter. Each source companion's hash remained unchanged.

| Workload | Baseline median / p95 | Candidate median / p95 | Matching records |
|---|---:|---:|---:|
| Indexed-header presence | 1.318 / 1.343 ms | 1.204 / 1.302 ms | 25,000 both |
| Ordinary root opening count | 56.477 / 57.488 ms | 56.443 / 58.314 ms | 25,000 both |
| Exact `MainlinePlies >= 1` | Not supported | 50.123 / 52.523 ms | 24,875 |
| Exact nonempty root opening | Not supported | 60.937 / 63.720 ms | 24,875 |
| Owned records + ID-set filtering (oracle lane) | Not a native exact query | 145.350 / 153.643 ms | 24,875 |

Thirty measured samples each for A and B, 15 for independently built baseline control A2; five interleaved blocks, identical input and release profile. Baseline control medians A2/A were .976 (header) and .965 (ordinary opening), while B/A was .914 and .999. Ordinary opening paired block ratios ranged .973–1.018. Exact opening costs about 8% over unrestricted opening in this measured corpus, without a second count traversal. Owned filtering performs additional materialization and ID collection; it is not a comparable old native exact-query speed claim. These results are specific to the named platform, data, and workloads, not a universal speed claim.

Raw hosted artifact `18126178529` (digest `sha256:17cb3954ec9e802f4ea77ae87bf9571f80b661cad41574f41c76b86b9c5f5468`); raw CSV SHA-256 `04a0c2c5703418265a2ae7da88c575b2f9fe9477de753db13d91f89ae7cc4fb3`. The repository qualification directory retains the raw CSV and parity receipts. These are immutable historical feature-candidate measurements. The initial version-stamped package was runtime-identical; the subsequently published GigaChess 0.6.1 pin requires new exact-source qualification below.

## Supplemental synthetic evidence

Two local 25k synthetic corpora repeated the admitted 112-case geometry fixture, including Chess960; the second mixed in independently authored standard-root empty/nonempty games. They are not 25k unique or real games. Each used 36 samples per arm, pinned CPU, interleaved ABBA/BAAB.

- Geometry repeated: unchanged header 1.6066→1.6283 ms; ordinary opening 19.8429→20.0065 ms (zero standard-root hits); exact count 18.1308 ms; owned records + ID set 100.7727 ms.
- Mixed: header 1.6062→1.6237 ms; ordinary opening 14.0615→13.9648 ms (9,375 hits); exact count 13.1527 ms (21,875 nonempty); exact opening 15.4112 ms (6,250 matches, excluding 3,125 empty root games); owned+ID set 80.7128 ms. Exact and ordinary results independently verified.

Local source output and reproduction script: `docs/qualification/exact-mainline-plies/local/`. The existing checked query contract remains authoritative across malformed and cancelled bodies; independent tests also verified wrong reported count, 0/1/1024 plies, variation exclusion, actual Chess960 fixture, stale source and cursor, unsupported Atomic tags and excessive variation depth, as well as earlier Boolean short circuits. No new indexed header capability is claimed.

## Foundation upgrade to published GigaChess 0.6.1

Version 0.6.0 could infer Chess960 for the ordinary FEN
`rnbqkb1r/ppppp1pp/3n1p2/8/1QP5/5P2/PP1PP1PP/RNBK1BNR b kq - 6 5`, where only the opposite king retains standard castling rights, causing legacy SI3/SI4 decoder rejection. The owning [GigaChess correctness patch](https://github.com/forceply/gigachess-rs/releases/tag/v0.6.1) is now present in the published crate. Exact archive SHA-256 `5f9ff3718e0c56f3d515cf0902da08e223bf465470cbab7373160b65adad9e7f`, archive VCS `51922bc493b5fd4e86f9aaffc7c36eb95eba0759`; all four ScidVault manifests resolve one nominal identity with published ChessDB 0.5.0.

A new actual legacy SI4 writer/read and independent SI3 fixed-width header/body transformation test checks that original FEN, standard variant, retained opponent castling rights, legal native move, exact 1-ply count and exact start-position opening query. No ScidVault-specific workaround or physical format change. Requalification of this exact foundation pin uses six OS/architecture pairs, MSRV, external archive consumers and paired public real data against the immutable prior 0.3.1 candidate `e5a9a742b89ca89897bae2952821ef22c9cf012d` (including the same exact-count lane in both arms). New measured results will be reported separately; do not relabel historical timings as the 0.6.1 runtime.
