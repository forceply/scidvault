# Benchmarking and qualification

Status: infrastructure bootstrap, not native format qualification.
No competitive measurements exist yet. The imported protocol tests exercise
only evidence machinery.

## Reproduction (protocol tests)
From the repository root: `python3 -m unittest discover -s scripts/tests -p 'test_*.py' -v`.
The hosted benchmark-harness workflow runs these same tests on six runner
labels. It is not a native runtime qualification job.

## Reuse inventory
| Source | Revision | Reuse targets | State |
| --- | --- | --- | --- |
| forceply/plybyte | 9fa3918f2c8de299f76d912070ef62c864dfdba5 | paired-bench.py, protocol tests, workload definitions | imported, 3 local protocol tests passed |
| itshak/cbvault | 01efaf3f7d1ab5dbba572ef10ecb0ffaeb87e4dc | scripts/bench-corpus, docs/benchmark-corpus.md, native and annotation benchmarks, corpus manifests | inspected; reuse source generator and lawful source tiers, not private ChessBase inputs |
| itshak/chessdb | 052af3f294cc55024179879b6f08085d7cf7de37 | universal-api-baseline.yml, compiler evidence and contract tests | inspected; candidate not final dependency pin |
| itshak/gigachess-rs | d7aa8387acf9ed6e838248e6b3607b377ce652af | prepublication-primitives.yml, paired native runtime evidence, six-runner matrix | inspected; adapt for native tests |
| Lakis01/Brett | 61cf21fa7f9a05f7031df5287e20b04741d9a7be | permanent GUI-independent baseline, reader/writer/accelerator | HEAD verified; component provenance and harness pending |

These references identify discovered source snapshots, not verified acceptance
of every listed candidate. Pin the coordinated dependency set after ChessDB
qualification. Preserve upstream licenses and separate import commits.

## Corpus disposition
CBVault's existing generator and manifests provide checksum-pinned Lichess
source data, original annotation recipes, 25k/1M/3.41M realistic tiers, 100k
rich and special cases. Reuse those exact logical records for matched
cross-format benchmarks; native SCID must be generated independently.
No dataset is newly approved for public redistribution by this bootstrap.
Verify the current data license and every output manifest before acquisition;
1k/5M/10M+ tiers, OTB data, independent SCID files and local-only datasets
remain pending. No corpus binaries have been committed.

## Required remaining evidence
See the active OpenSpec for exhaustive matrix, independent conformance,
local private-data qualification and regression gates. Until native adapters
exist, benchmark results, baseline histories, platform runtime evidence,
and release qualification remain NOT RUN. Unsupported comparisons are N/A,
not successes. Never publish raw private-input logs or command paths.
