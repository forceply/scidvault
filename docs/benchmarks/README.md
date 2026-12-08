# Benchmarking and qualification

Status: development qualification with executed independent SI3/4, native query, writer, resource and large-corpus gates. See the [current acceptance dossier](../qualification/v0.1-preintegration.md) and [performance ledger](../qualification/cross-library-performance-ledger.md). The sections below preserve historical checkpoints; their earlier pending statements do not describe current status. The imported protocol tests exercise evidence machinery only.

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

## Initial native comparison diagnostic
`examples/physical_bench.rs` is a development executable, not a supported
driver API. It loads the three files in memory and validates/replays native
moves with Board96. `scripts/comparison/run.py` runs fresh processes in
rotating order, isolates source copies and checks source hashes before/after,
retains first-run and warm-filesystem timings, per-child peak RSS, and hashes
of normalized per-game mainline UCI sequences outside timed regions.
Do not confuse process RSS (including process-launch overhead) with heap
allocation counts or retained driver memory. The first run is not proven
OS-cold. The report deliberately does not claim equal full-record coverage:
Brett/scidtopgn materialize richer records, chess-scid-rw materializes a
different internal tree, ScidVault currently streams raw annotations.
Brett's automatic accelerator is included in its first open and reported
separately from cached opens. No competitive speed claim before parity and
matched full logical coverage.

Hosted diagnostic generates 1k and 25k actual Lichess games from the pinned
CC0 January 2013 archive using the pinned independent scidtopgn writer. Source and output
hashes, exact reference revisions and aggregate reports retained. GPL tools
are standalone executables on hosted CI only, never dependencies of the
ScidVault crate, and their binaries and source data are not uploaded.
Public artifacts contain timing, environment, hashes and aggregate counts.
The 1339-record official SCID fixture local run is a single-driver
diagnostic, not a competitive baseline (fixture not redistributed).

The first hosted comparison (run 47932825294) built all four adapters
successfully and verified the Lichess source hash. It failed before
native corpus creation: Ubuntu's SCID package did not provide the
expected pgnscid executable. No competitive measurements resulted.
The replacement uses the pinned independent scidtopgn CLI in strict
import mode, with exact generated counts and hashes, and splits the
reference-only and full-with-Brett jobs. The writer is independent of
ScidVault, but the scidtopgn reader is not independent of its own writer.
Official SCID cross-reader/writer qualification remains required.

## Internal file-backed source

The SI3/SI4 source keeps the native index and decoded name tables in memory,
with configurable input byte limits. It reads individual game records via
positional I/O into reusable scratch rather than loading the full game file.
It checks companion metadata on entry and exit of each read scope; callers
must still prevent concurrent external mutation. These checks are not a
transactional snapshot or a proof against same-stamp modifications.
This is an internal implementation, not a qualified public driver.

On the local official SI4 fixture, the release file-backed test scanned all
1,339 records and 108,805 moves, with final reusable body capacity 4,722
bytes. No external fixture bytes were added to the repository.

## Hosted real-game diagnostic results

Run [47934490689, quick-independent](https://github.com/forceply/scidvault/actions/runs/47934490689/job/147031405013)
at e2ff733175940caec6ba2b5c500b94581fd0af29 passed both corpus tiers.
Seven rotating fresh-process paired samples on Linux x86-64, Intel Xeon
6975P-C, four logical CPUs, rustc 1.97.1, release profile, LTO disabled,
16 codegen units; warm filesystem. Source hashes and reference revisions
are retained alongside the reports.

| Implementation | 1k scan median | 25k scan median | 25k open median |
| --- | ---: | ---: | ---: |
| ScidVault | 3.972 ms | 90.526 ms | 3.393 ms |
| scidtopgn | 26.926 ms | 713.202 ms | 11.642 ms |
| chess-scid-rw | 779.020 ms | 20,885.406 ms | 6.246 ms |

Exact ordered mainline hashes agree for all three paths: 61,169 moves
on 1,000 games and 1,658,987 moves on 25,000 games. These timings are
diagnostics, not equivalent full-record measurements or release gates.
The process-launch RSS floor dominates the recorded small-corpus values;
do not infer relative heap usage from them. File-backed ScidVault was
implemented after this measured revision and is not included in this run.
Reports: [evidence/47934490689-quick-independent](evidence/47934490689-quick-independent/).

The initial local buffered-versus-positional comparison on the same 1,339
official records (11 paired samples) produced identical mainline hashes and
move counts. Buffered open/scan medians were 0.244/10.996 ms; positional
0.179/14.952 ms. Positional I/O reduces initial body loading and bounds body
scratch but this per-record strategy has approximately 36% higher median
sequential scan time on this fixture. Retain both as diagnostics; qualify
buffered windows or another bounded sequential strategy before selecting
the production scan implementation. No regression waiver or release gate
is inferred from these measurements.
[Raw measurements](evidence/file-backed-1339.json).

## Complete Brett diagnostic

Run [47934490689, full-with-brett](https://github.com/forceply/scidvault/actions/runs/47934490689/job/147031404692)
passed exact ordered mainline hashes across all four implementations on
both real-game corpora. Seven paired release samples at e2ff733.
Results (median scan milliseconds, 1k / 25k): ScidVault 3.916 / 89.468;
Brett 77.540 / 2151.182; scidtopgn 26.929 / 707.169; chess-scid-rw
775.913 / 20710.299. Cached 25k opens: 3.254 / 45.083 / 11.291 /
5.975 ms respectively. Brett generated 151,415 auxiliary bytes for 25k.
The paths do different amounts of owned materialization: diagnostic only.
Raw reports: evidence/47934490689-full-with-brett.
