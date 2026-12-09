# Preliminary ChessDB final-contract adoption

## Immutable comparison checkpoints

- v0.1 production-development baseline: 7fddfa3f5f80b352dd4bec0cade137cabcdef941.
- v0.1 integration experiment: 4e22797dc0e8b51c0677b3896fa6656e56904dbc.
- v0.2 pre-integration baseline: f098d24320f717ac2e50bc290f86f2dd2c5c5c60.
- v0.2 combined experiment: 59c00c9fdaa4f76e4bf9a2fd5f44065170b43509.
- Exact common dependency: ceba817d82c8b5b15bfef8b033f418e3141cc4a5
  (chessdb and chessdb-exec, 0.2.1 git candidates; not yet a published
  0.2.1 release). GigaChess remains =0.4.1.
- Original development branches and main are unchanged.

The integrated SI5 branch preserves statically specialized native metadata
views and shared native logical projection. The canonical contract's typed
rating facts replace the old numeric Elo accessors, and all supported missing,
undecodable and unsupported rating domains are checked between borrowed and
owned records. The original public SI3/4 API migration is reused. This does
not activate a public SI5 driver or establish full release qualification.

## v0.1 evidence

48177941609 completed 30 independent paired native-copy measurements for
25k plain records and 1k rich records with exact output parity. Paired median
copy ratios B/A are 1.01091896 and 0.98017861; open ratios are 0.99006131 and
1.01910478. Memory ratios are 0.99703585 and 1.00672217. Do not waive the
small plain-copy regression without reviewing repeatability and the other
native performance gates. The complete inspected receipts are retained here.

Strict correctness, native physical runtime, independent conformance,
metadata, historical SCID3, deterministic parser robustness and writer fault
qualification passed at earlier commits of the same integration experiment;
4e22797 changes only paired comparison scripts. Comparative reader and writer
runs 48177941656 and 48177941962 remain pending.

## v0.2 pre-integration native baseline evidence

48168495189 has four completed jobs as of inspection. Full receipts for
1k, 25k, 100k and rich are retained. 1M remains pending. On the 100k tier,
median scan times in milliseconds were:

| Workload | ScidVault | Official SCID |
| --- | ---: | ---: |
| header | 41.454 | 32.801 |
| fast-mainline | 1063.889 | 133.730 |
| mainline | 1980.832 | 331.750 |
| tree | 2029.698 | 360.392 |

The timed sinks matched. The validation and materialization paths differ;
these are not interchangeable full-API workloads. QtScid, libscid and
chess-scid-rw admitted for their scoped 1k/25k operations. JFXChess failed
to compile because the default Maven compiler plugin targets Java 5;
the combined experiment pins the Java 21 compiler invocation. Admission
still requires actual successful builds and result equality.

## Requalification

59c00c9 submitted the existing hosted SI3/4 and SI5 qualification matrix
including strict correctness (48179765291), full SI5 fixtures (48179765297),
SI5 owned real corpora (48179765285), capacity (48179765323), raw-field
oracle (48179765329), native runtime (48179765160), fuzzing (48179765459),
metadata (48179765163), legacy comparative (48179765173), writer regression
(48179765269), and same-runner pre/post integration native comparisons
(48179765289). Historical SI5 (48179908631) and Scid vs PC (48179913994)
were explicitly dispatched at the combined revision. These are submissions,
not passed qualification results. The native comparison rebuilds A and A2
from f098d24 in independent target directories beside B. No production
optimization is included. Original 5M/10M and 1M owned scale remain pending
at inspection; no capacity conclusion has been accepted.

## Subsequent inspection and capacity remediation

The original pre-integration 1M physical and owned qualification completed
(48166094788): 1,000,000 records, 66,636,922 mainline/all moves, 11,676,264
comments, 3,003,555 NAGs and 7,014,111 extra tags. Exactly 1,000,000 native
empty-name spellings were explicitly normalized to logical Missing in owned
projection; physical raw-name comparison was unchanged.

All five preintegration native-comparison tiers (48168495189) passed.
The 1M scan medians (milliseconds) are:

| Workload | ScidVault | Official SCID |
| --- | ---: | ---: |
| header | 557.169 | 405.160 |
| fast-mainline | 13508.372 | 1530.030 |
| mainline | 22573.285 | 3820.764 |
| tree | 24422.183 | 4238.682 |

At the integrated revision 59c00c9, strict Rust tests reported 72 passed,
zero failed, two ignored. Extended SI5 (8/8), historical SI5, six-platform
runtime, SI3/4 conformance, fuzzing, local receipt harness, raw-field oracle,
metadata, native resource and writer qualification passed. Integrated full
physical and owned real-corpus gates passed 1k/25k/100k; 1M was still running.
The first two same-runner paired SI5 benchmarks passed all sinks:

| Scan | 1k real B/A | 1k rich B/A |
| --- | ---: | ---: |
| header | 0.9906 | 0.9915 |
| fast-mainline | 0.9943 | 0.9886 |
| mainline | 1.0082 | 1.0036 |
| tree | 1.0036 | 1.0009 |

No blanket no-regression verdict: larger tiers and the v0.1 query/session
comparison remain pending. Integrated SI4 native-copy paired run
48179765269 on the combined SI5 candidate reports B/A 1.02777 (25k plain)
and 0.98032 (1k rich); A2/A 1.00076 and 1.00047 respectively. The plain
direction agrees with the earlier v0.1 experiment's 1.01092 ratio, but
the revisions differ, so this is not a strict repeat of the same build.
Both matched exact native output. Retain as an open performance finding.

The full legacy comparative job failed at an unterminated Python string
in the paired session harness after successful earlier measurements.
The normalization is now syntax-correct and verified against both exact
source files; reruns 48186012858 (v0.1 37d9eba) and 48186006029
(combined d4da615) were submitted.

### Bounded exhaustive native capacity

The original 5M/10M import completed in the owner-observed logs, but the
subsequent exhaustive Python PGN oracle was silent. Live status alone
does not prove a deadlock. The old exhaustive PGN workflow is retained
for explicit dispatch and has added progress logging; already-running
jobs are untouched. The new separate workflow 48186870982 (0e96f7b)
compares every canonical record byte from the two independent native
decoders, without PGN serialization or an unbounded intermediate file.
It uses bounded chunk queues, records exact matching bytes and SHA-256,
reports progress, and fails on 180 seconds of no output. The capacity
timing stage is separately admitted by native parity and deterministic
256-record PGN samples at the first, each million boundary and final
window. This is exhaustive native canonical output equality plus
sampled PGN semantic comparison, not an exhaustive independent PGN
parser receipt. Standard chess corpus scope; Chess960 is covered by
the separately qualified geometry/edge/starting-position matrices.

The hosted smoke succeeded:
- Rich: 1,000 records, 241,427 moves, 177,221 comments, 184,200 NAGs,
  51,882 variations, 13,429,743 exactly matching canonical bytes.
- Held-out: 7 records, 28 moves, 35 comments, 49 extra tags checked by
  full independent PGN parity, 6,636 exactly matching canonical bytes.
Both smoke corpora also passed complete separate physical and owned PGN
comparisons. The 5M and 10M jobs are gated behind that success; no
completed capacity result is asserted yet.

JFXChess's corrected Java 21 Maven invocation reached an unrelated GUI
compile error (missing DividerDragTracker). Separate hosted admission
48187649840 builds only the transitively reachable native database
classes, leaving upstream source unchanged. No rank before output parity.

### Canonical native session follow-up

Separate branch experiment/scid5-native-session, 10ab6b0, adds immutable
file-backed SI5 read scopes with independent per-caller scratch,
shared Windows positional I/O synchronization and the actual canonical
ChessDB RecordBrowse, RecordRead, HeaderProjection, LifecycleRead and
RecordStream traits. It shares native pagination and snapshot creation
with SI3/4. The new internal family implementation advertises only
implemented profiles. Advanced search, opening and witness profiles,
public activation and performance acceptance remain outstanding.
Strict and six-platform tests were submitted; no new branch is accepted
before their actual completion. The pre/post contract benchmark candidate
remains separate from this follow-up.

### Completed intermediate integration evidence

Both obsolete exhaustive-PGN capacity runs (48159444428 and
48179765323) were explicitly cancelled at the owner's request. All
four jobs reached cancelled status. The replacement native capacity
jobs 48186870982 started after the successful smoke gate.

The canonical native session checkpoint 10ab6b0 passed strict Rust
(75 passed, 0 failed, 2 ignored; 48188168629) and the entire six-platform
runtime matrix (48188168425). Subsequent query checkpoint 9a94294
shares the existing ChessDB ReplayPlan, annotation matcher, replay tree,
pagination, and variant-specialized scanner across SCID families. It
does not enable legacy-only reachability certificates on SI5. Native
Chess960 query/witness parity tests against owned Board96 replay were
added. Qualification 48189955292 and cross-platform 48189955232 are
pending. This is still an internal experimental session; opening
profiles and complete independently qualified query coverage remain
outstanding.

The integrated SI5 25k and 100k paired comparisons completed
(48179765289), with exact output equality for every admitted arm:

| Workload | 25k paired B/A | 100k paired B/A |
| --- | ---: | ---: |
| header | 1.00241 | 0.99955 |
| fast-mainline | 0.99514 | 0.99444 |
| mainline | 1.00950 | 1.00141 |
| tree | 1.01174 | 1.00034 |

A/A2 controls were stable. The 25k mainline/tree increases remain
visible, not waived. The 1M paired tier is still pending. The
independent Java library admission passed (48187649840): rich 1k
mainline median latency 84.052ms ScidVault, 25.132ms official SCID,
515.603ms JFXChess; matched output, fresh-process JVM execution,
not a steady-state JIT comparison. The isolated sourcepath build
avoids the unrelated missing GUI class. No Java source modification.

### Completed scale and paired qualification, 2026-12-09

The final 1M independent physical and owned PGN parity gate passed
(48179765285). Both large capacity native canonical stream comparisons
passed (48186870982). Official producer C++ and Rust outputs were
compared byte-for-byte. All sample PGN checks passed, source companions
were unchanged. These standard-chess archive prefixes contain zero
variations; rich/Chess960 correctness is qualified separately.

| Records | Moves | Comments | NAGs | Exact matched canonical bytes |
| ---: | ---: | ---: | ---: | ---: |
| 5,000,000 | 333,492,964 | 49,452,924 | 12,670,044 | 8,773,974,476 |
| 10,000,000 | 666,619,782 | 96,052,629 | 24,479,627 | 17,475,918,301 |

| Records | Open ms | Header ms | Validated physical scan s | Peak RSS KiB |
| ---: | ---: | ---: | ---: | ---: |
| 1,000,000 | 63.927829 | 14.702377 | 9.644985734 | 96,068 |
| 5,000,000 | 361.706202 | 66.206374 | 55.863858252 | 463,952 |
| 10,000,000 | 646.484129 | 160.696786 | 95.074992425 | 924,044 |

Five samples per tier, independently qualified inputs, warm filesystem,
fresh processes. Capacity resource limits explicitly enlarged. The
10M database is 4,491,949,628 native bytes (SG5 3,630,161,422 bytes).
Sparse >4GiB addressing is separately tested, not implied here.

Final same-runner paired 1M baseline (48179765289), exact sink parity:

| Workload | A ms | B ms | Official ms | Paired B/A |
| --- | ---: | ---: | ---: | ---: |
| Header | 428.229 | 428.761 | 339.326 | 0.99702 |
| Fast-mainline | 10528.591 | 10472.691 | 1361.262 | 0.99513 |
| Owned mainline | 19718.863 | 19994.678 | 3325.841 | 1.01342 |
| Tree | 20232.079 | 20503.850 | 3610.363 | 1.01146 |

Different validation/materialization scope from official C++. The
owned mainline and tree regressions are not waived. First isolate
redundant validation/replay and bounded sequential source access,
then qualify performance against the frozen integration checkpoint
and pre-integration baseline. No unqualified accelerated path enabled.

The shared native query revision 9a94294 passed strict Rust (76/0/2),
six-platform runtime, independent SI3/4 conformance, historical SI3,
metadata, robustness, fuzzing, and comparative diagnostics
(48189955292, 48189955232, 48189955197, 48189955247, 48189955163,
48189955260, 48189955248, 48189955195). Both previous SI4 paired
comparative reruns also passed (48186012858, 48186006029); retained
exact 100k unprepared-session paired evidence. At 9a94294 median
paired changes range from -0.665% to -2.121%; metadata and exact-first
p95 increases remain visible. This does not resolve SI4 writer
regression findings or imply a complete public SI5 driver.

All receipts here are diagnostics tied to exact commits, not release
authorization. The original capacity runs remain cancelled.

### Phase 1 optimization program

Owner-directed two-stage performance program: see
openspec/changes/add-scid5-read-support/performance-plan.md.
Single-pass 746091a passed eight independent SI5 fixture suites
(48236413261) and six runtime platforms (48236370135), strict Rust
77/0/2 (48236370257). Same-runner paired 100k results (48236416803):
header -0.022%, fast-mainline -43.363%, owned mainline -24.850%,
tree -24.286%. All admitted sink outputs matched. 1M still pending.
25k with Qt comparator: native owned mainline 505.157ms vs
Qt 661.406ms, official 121.783ms; tree 521.937ms vs Qt 669.000ms,
official 131.277ms. Native validated fast-mainline 231.337ms vs
Qt 39.929ms, official 41.898ms; different validation scope. No general
C++ parity claim.

Independent experiments: shared bounded sequential windows 869818e
(initial compile failure 9ce6321 retained; corrected strict 48248756535
passed), demand-specific validated GigaChess projection 92dcd32,
release codegen ba6196d. Paired focused C++ suite requires both target
arms; all additional correctness/performance results pending at this
checkpoint. Original integration baseline is preserved.

### Follow-up phase 1 results and parallel research authorization

Owner updated the program on 2026-12-09: separate clean-room observation
can begin in parallel now; research remains mandatory even if phase 1
beats both C++ targets. No unreviewed source-derived implementation
guidance crosses into the production environment.

Single-pass 48236416803 completed all tiers. Paired 1M changes:
header -0.428%, fast-mainline -43.120%, mainline -25.350%, tree -24.772%.
Native medians 513.102ms, 8153.977ms, 19587.092ms, 20134.251ms;
official 392.448ms, 1587.702ms, 4304.331ms, 4600.234ms.
Output parity passed. Different validation/materialization scope remains.

Window candidate 869818e passed strict, six-platform and independent
legacy gates. 48248759270 25k paired changes +0.344%, -5.201%,
-2.906%, -2.792% (header, fast-mainline, mainline, tree).
Rich +3.182%, +0.682%, +2.108%, +1.615%; do not waive mixed results.
Release codegen ba6196d passed correctness/runtime/robustness;
48249190728 25k -5.243%, -1.011%, -2.293%, -2.380%;
rich -14.854%, -0.962%, -1.570%, -1.200%.
Both C++ arms admitted in every workload.

Cache-demand 92dcd32 failed compilation: higher-ranked FnMut visitor
lost generality when choosing function items. Corrected static generic
dispatch a455706; independent fixture run 48266801066 and focused
paired run 48266807236 submitted; no performance claim yet.
Sparse owned projection 2dde15b independently tests reusable sparse
comment spans and bounded native ply-count allocation hint, preserving
validation of actual decoded ordinals and all comment bytes. It is
isolated from the cache-demand experiment and compared with ba6196d.

### Phase 1 continued — 2026-12-09, independent research active

All eight SI5 independent fixture suites, all six runtime platforms,
strict Rust, independent legacy conformance, metadata and historical SI3
passed for cache-demand a455706 and sparse-owned 2dde15b.
Cache-demand robustness/fuzzing/comparative diagnostics also passed.

Same-runner paired latency changes, percent (negative is faster):

| Candidate / tier | Header | Fast-mainline | Owned mainline | Tree |
| --- | ---: | ---: | ---: | ---: |
| a455706 / 25k | +0.004 | -5.767 | -7.943 | -8.030 |
| a455706 / rich | -1.897 | -10.479 | -6.060 | -5.693 |
| 2dde15b / 25k | -0.341 | -0.314 | -5.413 | -5.881 |
| 2dde15b / rich | +0.497 | +0.400 | -3.660 | -2.332 |

Receipts 48266807236 and 48267079006. All target C++ arms admitted.
Rich cache-demand A/A2 varied by up to 5.804%; the native fast-mainline
win is larger than its control, while the owned-path improvements need
combined requalification. Sparse metadata/header changes are small and
not treated as accepted regressions or speedups. RSS essentially flat
or slightly improved. These are separate A/B experiments; do not add
the percentage changes across runners.

Consolidated candidate bf9000a contains sequential windows, demand-specific
checked GigaChess replay, release LTO and sparse projection. Strict and
eight independent SI5 fixtures passed, full focused C++ paired matrix
48291562326 against 746091a submitted. The window candidate's prior rich
regression remains subject to attribution and aggregate acceptance.

Two independent follow-ups fork bf9000a:
* 4e5a592: retain complete parent state only when the following physical
  annotation suffix leads to a variation; checked replay remains
  mandatory. Full cache path still retains parent for every move. Strict,
  robustness and fuzzing passed. Independent fixtures 48291651451,
  focused C++ ablation 48291656599 pending.
* bab246f: lazy native name directory resolution, shared scalar calendar
  specialization and actual SI5 session/query/explorer paired diagnostic
  against bf9000a. Calendar test covers 28,672 combinations of year,
  month, day, state, event-date and negation. Query benchmark includes
  exact position count/page, opening count/statistics/page, event text,
  game date, event date, Elo and date-filtered opening count. Independent
  A/A2/B builds use identical benchmark source and exact stable digest
  with official-produced and independently verified corpora. Query
  benchmark 48292280045 is a Rust-to-Rust performance experiment;
  do not represent it as equivalent C++ query performance.

Owner has launched the separate observation agent. No restricted source,
unreviewed research output or implementation suggestions from that room
have been accessed by this phase-one implementation work.

### Phase 1 continuation — consolidated and query qualification

Consolidated bf9000a passed strict, independent SI5 fixtures (all 8),
runtime (all 6), legacy independent conformance, historical SI3,
metadata and robustness. Focused paired C++ 48291562326: 1k, 25k and
rich completed, 100k/1M active at this checkpoint. Both C++ comparators
admitted, exact physical/owned/sink parity. Paired deltas in percent
(negative is faster, relative to single-pass 746091a):

| Tier | Header | Fast-mainline | Owned mainline | Tree |
| --- | ---: | ---: | ---: | ---: |
| 1k | -4.792 | -10.835 | -17.030 | -16.876 |
| 25k | -12.724 | -9.271 | -15.098 | -15.496 |
| rich | -6.544 | -7.695 | -9.820 | -8.651 |

4e5a592 variation-state ablation passed all eight fixtures and both
paired tiers 48291656599. 25k header +0.198%, fast -6.674%,
owned -2.687%, tree -2.508%; rich +0.070%, -2.642%, -1.509%,
-1.905%. Rich owned change is close to A/A2 control (-1.332%);
not an independent strong win in that workload. Header changes
are small. No aggregate regression waiver.

bab246f metadata/query experiment passed strict, runtime, independent
legacy conformance, metadata and historical SI3. All ten query
workloads matched output fingerprints on both corpora (48292280045).
25k paired deltas: game date -82.502%, event date -88.053%, Elo
-46.255%, event text -19.017%, exact count +0.450%, opening count
+0.635%, stats +1.101%, opening first -1.150%, exact first -2.316%,
date-filtered opening count +0.582%. Small positive changes require
regression attribution, not an unconditional adoption decision.
Rich metadata/date/rating improvements reproduced, board query
medians slightly improved. These are Rust-to-Rust query measurements,
not claims of C++ query parity.

4afb990 transfers exact membership, Elo specialization and shared
material-transition specialization to SI5. Retains full physical scan
for unprepared exact membership and full shared fallback. Strict
48297822382 passed. Paired query suite 48297821698 rich job passed,
25k active. Material-specific independent workloads remain necessary.

Reachability experiment 198ab0e shares the legacy one-bit native
summary verifier and prefix traversal via static format specialization.
Only explicit preparation can enable pruning/early stop. Requires full
physical replay of active records, validated standard starting position
and actual matching pawn summary. Noncertified/custom/variant/mismatched
records retain full replay, errors and cancellation fail preparation.
No change to default unprepared query contract. Initial lint failure
48298199840 was manual_option_zip; lazy probe construction is deliberate
and matches the qualified legacy implementation. Corrected 198ab0e
uses the same documented lint exception. Prepared-query diagnostic
48298395490 uses same frozen f27c2ba code in A/A2/B, only B requests
preparation, records preparation latency and retained bytes separately.
Pending correctness and performance; no acceleration claim yet.

### Phase 1 continued — 100k and explicit preparation, 2026-12-09

100k consolidated bf9000a paired C++ tier 48291562326 completed:
header -13.884%, fast-mainline -16.645%, owned mainline -15.240%,
tree -15.790% against 746091a. Native medians respectively
48.185/777.132/1710.250/1756.049ms; official
39.574/168.576/492.079/525.726ms; Qt
39.529/159.805/2673.009/2701.655ms. Exact output parity, both C++
arms admitted. Work scopes remain distinct; 1M active.

4afb990 unprepared specialization 48297821698 completed both tiers:
25k exact count -15.94%, first page -7.52%, Elo -20.05%,
event name +2.65%, game date +15.72% (A/A2 -5.61%), event date
-12.08%; rich exact count -21.95%, first page -21.93%, Elo
-35.03%, event name +2.57%. No regression waiver. The date path
was not logically changed by this specialization; codegen/noise
attribution and repeat controlled measurements remain required.

f27c2ba prepared rich benchmark 48298395490, 15 randomized paired
rounds: exact count -91.84%, opening count -90.22%, opening statistics
-90.17%, opening first page -89.61%, exact first page -91.33%.
All ten output fingerprints matched. Preparation median 21.319610ms,
1,000 certified, 128 retained bitmap bytes (excludes source and scratch).
The 25k tier remains active. Strict test lint identity_op failed on
198ab0e; 842e870 corrected the test expression without production
change and strict 48301766591 passed. No prepared/cold equivalence
claim, no final acceptance while larger qualification is outstanding.

d4bbbe8 transfers explicit bounded parallel count execution from the
legacy driver to SI5. Same serial/parallel membership evaluator,
one immutable shared directory, per-worker bounded 1MiB windows and
2MiB stacks (additional decoder scratch), ordered worker error reduction,
1..8 admission, no implicit threading, serial fallback for prepared
exact and metadata paths. Source session stop callback is Sync for
scoped workers; source-open and record-local callbacks remain unchanged.
Geometry test compares worker counts 1/2/4/8, invalid counts and busy
admission. Hosted 48301993076 rotates worker order across six workloads
(exact, all variations, material, persistence, annotation, combined
annotation/position) with serial output equality and independent native
physical and owned corpus parity. Strict 48301994767 pending.
This is within-Rust scaling, not a single-threaded C++ comparison.

### Phase 1 continuation — prepared 25k, parallel rich and borrowed moves2

Prepared query 48298395490 completed both tiers, all ten exact output
fingerprints matched. 25k exact count 109.341 -> 6.234ms (paired -94.31%),
opening count 117.079 -> 7.266ms (-93.79%), statistics 117.386 ->
7.449ms (-93.64%), opening first 0.417 -> 0.105ms (-75.00%),
exact first 0.417 -> 0.114ms (-72.59%), date-filtered opening
117.028 -> 7.264ms (-93.81%). Preparation median 112.103308ms,
25,000 certified, 3,128 retained bitmap bytes only. Amortization
roughly two full counts for the measured target. Explicit preparation,
not cold-search performance; no C++ query equivalence claim.
842e870 strict, six-platform runtime and independent legacy conformance
passed. Full final-scale and merged-candidate qualification pending.

d4bbbe8 strict 48301994767 passed. Rich parallel workload 48301993076
passed serial parity for every sample. Four available CPUs; median ms
for 1/2/4/8 workers:
exact 17.345/8.625/7.049/10.167;
all variations 26.159/13.162/10.861/12.941;
material 16.722/8.554/6.965/8.919;
persistence 25.644/12.920/10.641/12.824;
annotation 30.021/15.198/12.499/14.617;
combined 30.189/15.201/12.497/14.581.
Do not automatically oversubscribe; 25k job pending.

79bb74d adds an internal, explicitly mainline-only borrowed moves2
projection with reusable scratch. Complete checked physical replay
and structural annotation attachment validation retained; metadata/text
materialization, logical annotation constraints, and owned alternative
construction are deliberately not promised. No stale-cache board
escapes; start is the original fully initialized Board. Geometry tests
compare every borrowed move word and initial board to owned retrieval
in both traversal orders, check cancellation and malformed suffixes.
Hosted same-binary alternating diagnostic compares exact start Board96
and mainline move-word digest, count and timing, not equal full-game
materialization scope or C++ performance. No speedup claim until
benchmark and strict qualification complete.

### Phase 1 continuation — parallel 25k, borrowed retrieval and material bounds

Parallel count 48301993076 completed both tiers, every sample equal
to the serial count. 25k runner available parallelism 4, median ms
for 1/2/4/8 workers: exact 87.727/44.062/32.110/35.035,
all variations 108.839/54.398/41.595/43.704, material
99.451/49.745/36.901/40.377, persistence
108.269/54.333/41.917/44.408, annotation 103.585/51.632/39.885/42.684,
combined 190.534/95.457/73.562/79.476. Eight workers slower in
all workloads. Explicit worker admission remains appropriate.

79bb74d borrowed moves2 strict 48305570769 passed. Rich 48305570124
15 alternating pairs, 1,000 records, 17,957 mainline plies, stable
digest baa81f52a35c81ee, owned projection 56.229371ms vs reusable
borrowed 20.856440ms (2.696x). Equivalent projected start and moves
only, not equivalent complete logical record fidelity. 25k active.

1f259df adds separate optional terminal-material certificate.
Only standard-start, promotion-free mainlines that successfully
complete checked physical replay and match the packed terminal
material field can receive a certificate. Monotonic role counts
provide a conservative interval from actual final counts to the
standard initial counts. Unknown geometry remains unconstrained.
The shared ChessDB-exec Material::may_match_bounds predicate is used
only for positive, single-leaf mainline material ID queries; no
positive membership inference and no pruning of unverified rows,
negated/mixed predicates, variations or witnesses. No new native
material-format assumptions beyond the existing independently
developed writer's packing, verified against actual replay. Explicit
preparation, one additional bitmap; preparation and memory measured
separately. Geometry tests compare prepared/unprepared counts and
budget admission. Six-query benchmark includes queenless, rookless,
low material, mirrored/passed-pawn persistence, material difference,
and all-variations fallback.

Initial d49bd67 strict passed but standalone logical writer storage
exhaustion gate 48306606336 failed because codec-level material bounds
introduced chessdb-exec into a codec-only qualification crate.
Corrected 1f259df moves query bounds to driver5, leaving codec
independent. Rerun writer-fault, independent SI5 fixture and material
performance workflow (48306940542) submitted. No acceleration
claim until receipts. No source-level clean-room findings accessed.

### Phase 1 continuation — million-game consolidated receipt and adaptive I/O

All five consolidated C++ tiers 48291562326 completed successfully.
1M paired deltas against 746091a: header -4.221%, fast-mainline -14.537%,
owned mainline -17.939%, tree -17.534%. Median ms B/official/Qt:
header 401.199/331.688/339.088; fast 5102.730/1373.400/1291.695;
owned mainline 12426.015/3327.163/21616.271; tree
12837.479/3613.086/21891.175. All admitted sinks match. Validation and
materialization scope differences preclude a general engine-speed claim.
No inference that full latest experimental stack has passed 1M yet.

Corrected material candidate 1f259df: writer storage exhaustion
48307115971 and all eight independent SI5 cases 48307121631 passed.
Rich 48306940542: 998 certified, 128 bitmap bytes, 20.052242ms
preparation. All six counts equal. Unprepared/prepared medians ms:
queenless 16.580/0.400 (5 matches); rookless 16.537/0.243 (0);
low material 17.102/0.240 (0); mirrored pawn persistence 17.039/1.836
(1); difference 16.268/1.183 (37); all variations fallback
28.384/28.434 (12). Very selective and impossible queries show the
largest gains; preparation is separate; no general material speedup
claim. 25k pending. Runtime 4 of 6 passed, macOS pending.

20a79db adaptive I/O candidate starts with 4KiB or full selected body,
increases to 128KiB then configured ceiling after close consecutive
selected ranges, resets density on large/backward gaps. Retains checked
range, max body, cancellation, immutable source and bounded buffers.
Only SI5 page/opening query paths opt in; fixed full streams and legacy
policy unchanged. Independent same-binary fixed/adaptive/positional
read test across strides 1/4/16/64/256/1024 verifies exact byte digest
and selected length; separate end-to-end paired query benchmark against
1f259df. Workflows 48308436690 and 48308444310, strict 48308437933.
No automatic adoption or performance claim.

2f920be re-applies earlier qualified 4e5a592 variation-parent retention
onto the newer material/parallel/borrowed stack, isolated from adaptive
I/O. Focused C++ paired comparison and independent fixture suite
submitted to re-establish benefit after integration.

### Phase 1 continuation — preparation and metadata regression attribution

Borrowed moves2 48305570124 completed both tiers. 25k corpus
1,648,722 mainline plies, digest 4a3ba595855850e0. Median
owned 210.603790ms, borrowed 109.105301ms; paired -48.2376%.
Same start/move projection parity, not full logical game parity.

Adaptive I/O 20a79db rich 48308436690: fixed/adaptive/positional
median ms at stride 1: 7.8826/7.8715/8.1349; stride 4:
2.6286/2.2138/2.2122; stride 16: 1.0502/0.5927/0.5779;
stride 64: 0.5306/0.1491/0.1446; stride 256:
0.3259/0.0371/0.0355; stride 1024: 0.0768/0.0088/0.0085.
Exact byte parity. End-to-end rich 48308444310: exact count -1.55%,
opening count/statistics +0.98%, opening first +1.04%, event name
+0.93%, exact first -0.91%, game date +2.55%, event date +2.66%,
Elo +2.19%, date-opening -0.07%. Mixed result; not accepted as
default I/O policy. 25k diagnostics and paired query tier pending.

2f920be integrated variation-state retention strict 48308588016
passed; independent 5/8 completed successful, C++ paired queued.

9edde81 implements common serial/parallel SI5 certificate preparation
for both reachability and material; const specialization, one final
bitmap, disjoint word ranges, shared parallel admission, bounded
threads and windows, ordered errors, no publication after failure or
cancellation. Independent geometry test compares every bit across
1/2/4/8 worker choices, checks invalid worker/budget/busy handling.
Strict 48309694785 passed. 57fa222 adds preparation-only benchmark
48309802890, fresh handles for each sample, 9 rotating rounds at
1/2/4/8 workers. Preparation count and retained byte parity per
sample; exact per-bit parity in strict fixture test. No speed claim.

d99f0de adds isolated metadata attribution 48309985370 against
bab246f, identical copied benchmark source, independent A/A2/B,
30 randomized pairs each with 32 repeated queries in one scoped
session. Event-name, game-date, event-date and Elo counts checked
every iteration; no code or policy change to production paths.
Intended to reduce measurement noise and identify whether the
accumulated stack actually regresses metadata relative to the
pre-native-specialization candidate. Existing regressions remain
unwaived; adaptive I/O not included in this stack.

### Phase 1 continuation — typed decoder projection and slot reuse

Integrated variation-state 2f920be passed all eight independent SI5
fixtures (48308596576). Rich paired 48308588133: header -1.273%
(A/A2 -3.606%, not a significant win), fast-mainline -7.951%,
owned mainline -2.230%, tree -2.191%. Exact output parity. 25k pending.
57fa222 strict 48309802868 and metadata diagnostic d99f0de strict
48309986200 passed. Preparation and metadata timing remain active.

539224d replaces the fast projection consumer event interface with
AnnotatedProjection/ProjectionEvent, exposing the fully initialized
start board, move words, move facts, traversal ordinal and annotation
data, but no post-start boards with stale hash/checker caches. Full
cache query and physical event paths remain unchanged. Geometry test
compares the narrow event sequence against the fully cached source;
independent physical and owned oracles remain required. Cursor byte
read uses safe checked get followed by increment, replacing generic
one-byte slice extraction. Focused paired comparison 48310595404,
strict 48310596233, independent 48310601824 queued.

d50cd05 reuses the already range-checked decoded moving-piece slot in
SI5 list updates. Capture removal and castling rook lookup remain
checked, GigaChess checked play remains the legality authority.
Debug assertions compare the reused slot with both forward/reverse
lookup invariants. Legacy writer/reader still use checked reverse
lookup through the common update function (lookup order now before
opponent removal; validate legacy regression). Separate paired
ablation 48310782592 against 539224d, strict 48310783149, independent
48310790477 queued. No speed or acceptance claim for either new
candidate. Adaptive IO remains isolated. All substantive tests
submitted to hosted CI, no clean-room source or raw notes consulted.

### Phase 1 continuation — material 25k, parallel preparation and dictionary selection

Certified material 48306940542 both tiers completed. 25k preparation
111.539568ms, 21,842 certified, 3,128 bitmap bytes. Before/prepared
median ms and count: queenless 127.491/70.834 (10,794), rookless
131.404/41.938 (3,879), low-material 131.505/32.990 (1,713),
mirrored pawn persistence 145.752/109.986 (9,979), difference
124.293/81.941 (8,652), all-variations fallback
155.004/154.972 (10,794). All counts match, preparation separate.

Parallel preparation 48309802890 rich completed, 4 available CPUs.
1/2/4/8 worker median ms: reachability 18.112/9.432/7.552/9.807;
material 18.407/9.640/7.759/8.639. Count and retained bytes parity.
25k pending.

Metadata attribution 48309985370 rich completed: paired event-name
+3.20% (A/A2 -0.88%), date -8.67% (-0.40%), event date -6.41%
(+0.07%), Elo -54.42% (-0.31%). The date regression does not reproduce
on this tier; event name remains a reproducible regression. 25k pending.

539224d and d50cd05 strict gates 48310596233 and 48310783149 passed;
independent and paired decoder suites outstanding.

5aa728c adds scoped lazy dictionary predicate memo for single
text leaves and their negation (white, black, event, site, round;
ID projection only). Reuses canonical Needle and Unicode folding,
same native encoding policy, unknown missing remains nonselecting,
invalid encountered names return the canonical undecodable error.
Does not inspect unused names or marked-deleted rows, no speculative
body I/O. Memo capped at 1 MiB by entry count, falls back to direct
evaluation when admission/allocation fails. Reference test compares
all five fields, exact/prefix/contains, five inputs and both polarities
over independent geometry, per row, with a body-access panic guard.
Strict 48312026272 and targeted 30-pair batched metadata benchmark
48312027711 against d50cd05 submitted. No new performance claim.
Remaining gates: independent full-scale qualification, legacy
regressions, actual final dependency release, and clean-room review.

### Phase 1 continuation — policy disposition and generation boundary

Adaptive I/O 20a79db completed both tiers, byte fingerprints exact.
25k fixed/adaptive/positional medians ms: stride 1
10.9503/10.9738/16.3149; stride 4 3.2527/3.2348/4.3864; stride 16
1.3208/1.4163/1.1501; stride 64 0.8204/0.3681/0.2788; stride 256
0.6670/0.0907/0.0620; stride 1024 0.5719/0.0232/0.0157.
End-to-end 25k 48308444310 all ten fingerprints match; paired
exact -1.62%, opening count -0.77%, stats -0.33%, opening first
-0.05%, metadata -1.18%, exact first +0.61%, date +4.35%,
event date +2.49%, Elo +4.27%, date opening +0.39%.
Decision: do not adopt adaptive I/O as default. Preserve both
diagnostics as evidence for genuinely selective future workloads.
No blanket waiver of small regressions.

539224d rich 48310595404 completed: header +0.295%, fast +0.859%,
owned +0.255%, tree +0.549%, exact sink parity. Typed event narrowing
is a correctness boundary rather than a demonstrated speed improvement;
25k and subsequent slot reuse pending. Consider separating cursor
byte ablation and interface safety if regression reproduces.

801b4cc internal generation-dispatch candidate based on 57fa222,
not the later unqualified decoder/dictionary branches. One native
family decision on open, one dispatch per scoped operation; all query,
stream and opening loops remain statically specialized. Common
experimental profiles and shared SessionCaps, bounded family-specific
options, explicit text encoding, native snapshot/cursor and error
semantics, reusable family-specific scratch in one internal wrapper.
No public export, no new write support. SI5 geometry fixture and
real authored SI4 writer fixture exercise opening, count, retrieval,
stream and cancellation; separate native SI3 historical conformance
retained. Independently rebuild A2 in legacy comparative query
harness; fresh legacy writer comparison submitted. All pending.
Legacy defaults selected for internal facade: 512 MiB index and
256 MiB namebase; caller can override. No new memory guarantee.

ForcePly ChessDB repository transfer verified via GitHub; latest
published release still v0.2.0 (tag 42d3ff7), main b9e68bb at
inspection. Current experimental pin ceba817 retained pending
official release and coordinated acceptance; no speculative upgrade
to moving main and no publication.

### Phase 1 freeze preparation — all pending experiment receipts and dispositions

As of 2026-12-09 14:27 UTC all fourteen outstanding workflow runs
checked completed successfully, including 801b4cc strict, legacy
comparative, native writer, SI3 historical and six runtime platforms;
both 539224d and d50cd05 independent eight-case SI5 suites; both
tiers for parent retention, projection, slot reuse, preparation,
metadata attribution and dictionary optimization. Passing workflow
means successful benchmark execution, not automatic speed acceptance.

25k parallel preparation 48309802890: 1/2/4/8 worker medians ms,
reachability 110.517/55.620/43.562/46.751, material
108.476/54.700/42.286/44.224. Four workers selected only by caller.

25k metadata attribution 48309985370 paired event name +3.85%,
date -3.14%, event date -7.88%, Elo -34.38%. Confirms name regression.
Dictionary memo 48312027711 rich and 25k exact fingerprints:
event name -92.24%/-91.75%, date +10.36%/+1.28%, event date
+18.29%/+13.71%, Elo +5.65%/+0.22%. Keep technique, not current
page code layout; investigate unrelated scalar regression.

Integrated variation state 48308588133 25k header -0.195%,
fast -3.572%, owned -1.051%, tree +0.856% (A/A2 +1.609%).
Rich results previously retained. No waiver; combined requalification.

Typed projection 48310595404 25k header +0.073%, fast +0.937%,
owned +0.796%, tree +1.158%. Preserve safety interface, revert checked
byte read change in next consolidated candidate. Slot reuse 48310782592
25k +0.076/+0.670/+0.020/+0.053%, rich +1.369/+7.240/-1.033/-0.211%
for header/fast/owned/tree. Reject slot reuse: poor rich traversal and
no convincing ordinary-corpus benefit. Adaptive IO default rejected
previously. No source-level clean-room materials consulted.

Legacy comparative 48314015889 exact 100k paired fingerprints:
exact count -2.59%, opening count -1.77%, stats -1.83%, opening
first +2.01%, metadata -6.84%, exact first -0.24%. Opening first
A/A2 -0.14%, reproducible regression not waived. Writer 48314015897
exact output bytes: plain open -0.585%, copy +1.484%, RSS -1.317%;
rich open +1.288%, copy -1.868%, RSS +0.086%. Plain copy regression
remains; A/A2 -0.044%. Fresh correction needed.

Consolidated candidate 218c469 combines 801b4cc generation dispatch,
bounded parallel preparation, prior reader/query/borrowed/material
improvements, typed projection, dictionary memo. Reverts Cursor::byte
experiment and excludes slot reuse and adaptive IO. Separate
non-inlined date and dictionary execution to limit scalar loop
codegen coupling. Strict 48324331117, robustness 48324331084,
metadata 48324331156 passed. Fresh metadata and C++ pairs,
independent fixtures and other CI active.

f724b6a follow-up legacy correction reserves mainline Node capacity
from bounded physical reported plies (never authoritative, fallible
growth preserved); count-free ID opening pages <=64 use 128KiB initial
window instead of 1MiB; ranked/counted and statistics unchanged;
canonical SortKey::by_id avoids unnecessary metadata key projection.
Writer A2 independently rebuilt. Fresh legacy strict, comparative,
writer and cross-platform suites submitted. One redundant duplicate
writer run 48324591109 intentionally cancelled, not a test failure;
48324590900 retained. Full C++ five-tier comparison against original
f098d24, 5M/10M capacity, end-to-end unprepared query comparison
against bab246f, independent SI5 fixtures explicitly dispatched.
These are candidate freeze gates, not a qualified/frozen baseline.
ChessDB registry release remains pending. No public export or merge.

### Phase 1 closing qualification — 2026-12-09

f724b6a strict 48324591099, all eight SI5 independent suites
48324739455, six runtime platforms 48324590949, historical SI3
48324590910, independent legacy 48324591135, metadata 48324590930
passed. Legacy 48324591156 executed exact paired parity; changes
vs 7fddfa3: exact count -3.47%, opening count -2.14%, stats -2.23%,
opening first -72.40%, metadata +3.95%, exact first +88.92%.
Writer 48324590900 exact native output and independently rebuilt
A2: plain copy -1.918%, rich copy -0.416%, RSS -2.409/-1.941%;
open +0.357/+1.834% (rich A/A2 -1.222%, inconclusive open tail).
Plain writer and opening first regressions corrected; metadata
and exact first require correction, no blanket performance waiver.

218c469 metadata ablation 48324329474: event name -93.19/-93.29%,
game date -9.80/-9.15%, event date -19.78/-4.77%, Elo +4.85/+11.74%
(25k/rich). Name and date corrections work; repeated Elo diagnostic
still regresses. C++ smoke 48324335395 relative 57fa222:
25k header -0.066%, fast +0.511%, owned +0.614%, tree +0.378%;
rich +0.562/+0.612/+0.296/+0.164%. Typed projection safety
retained; full combined comparison required.

Original 48324717869 rejected invalid baseline SHA before timing;
48324731160 failed building a newer harness against old baseline
without preparation methods. Corrected reruns 48337039816 (actual
f098d24 SHA resolved via git), 48337046197 (compatible 842e870).
Query rerun BOTH passed exact fingerprints, all ten median paired
changes favorable on both tiers: 25k exact -3.33%, opening count
-1.17%, stats -1.06%, first -3.48%, metadata -85.71%, exact first
-4.61%, date -34.84%, event date -20.84%, Elo -5.02%, date opening
-1.06%; rich -3.85/-2.37/-2.15/-0.92/-72.26/-5.06/-5.04/-12.87/
-4.23/-2.38%. Compatible baseline differs from originally intended
bab246f; no claim that these timings resolve the separate Elo
diagnostic. C++ 1k/rich completed exact parity; remaining tiers active.
1k vs original header -12.778%, fast -49.217%, owned -34.941%,
tree -33.863%; rich -4.834/-51.616/-33.637/-27.838%.

Capacity 48324724857 ALL passed exact source f724b6a. 5M matched
8,773,974,476 canonical bytes, 333,492,964 moves, 49,452,924 comments,
12,670,044 NAG; median open/header/scan 510.319/62.073/66,679.035ms,
463,856 KiB peak RSS. 10M matched 17,475,918,301 bytes,
666,619,782 moves, 96,052,629 comments, 24,479,627 NAG,
median open/header/scan 518.822/68.467/77,430.627ms,
923,964 KiB peak RSS. No variations on capacity corpus; rich,
Chess960 and pathological fixtures are separate gates. Explicit
capacity limits; no cross-run timing regression conclusion.

Final correction 970dd6a (test-only correction 0704123):
direct scalar Elo selection using existing canonical native Elo
decoder, no name lookup or replay plan, same left-to-right
short-circuit and Unknown semantics; shared reference per-row
parity across five valid ranges, both sides and conjunctions.
Legacy count-free ID pages <=64 use 128KiB window as already
qualified for opening rows, full scan policy unchanged.
Legacy event count hoists dictionary size and reads the specific
native event ID via one shared accessor. No new broad optimization
scope. Strict test on 970dd6a superseded after correcting invalid
unbounded fixture (cancelled 48342358297); exact test-only successor
0704123 strict 48342498276. Performance on identical production
code: legacy comparative 48342358372, metadata 48342358111,
query 48342366492. Pending, no acceptance claim. Phase 1 not frozen.

### Final measured regression closure and remaining evidence

0704123 exact strict 48342498276, independent legacy 48342498488,
metadata 48342498145, six runtime platforms 48342497972 all passed.
970dd6a differs only in the test range; historical 48342358486,
coverage-guided 48342358311 and deterministic robustness 48342358438
passed. Legacy comparative 48342358372 six exact outputs, all paired
medians improved vs original 7fddfa3: exact count -4.46%, opening
count -3.78%, stats -3.48%, opening first -74.88%, metadata -10.15%,
exact first -28.14%. Previous opening and writer gains retained in
code; previously measured writer evidence applies to f724b6a.

Metadata 48342358111: 25k event-name -93.42%, date -3.86%,
event-date +2.87% (A/A2 +1.89%), Elo -50.85%; rich -93.98/-14.08/
-7.57/-61.86%. All fingerprints match. Elo regression corrected.
End-to-end 48342366492 exact output parity, vs 842e870:
25k -5.43/-2.05/-2.85/-2.56/-90.73/-12.43/-13.01/-15.91/-45.01/
-2.19% for exact count/opening count/stats/opening first/metadata/
exact first/date/event-date/Elo/date opening; rich -4.72/-1.12/
-1.07/-1.14/-74.29/-5.39/-1.21/-10.20/-57.34/+5.64%.
Two small residual differences need targeted verification; not waived.

Full C++ comparison 48337039816 f724b6a vs original f098d24:
25k paired header -4.317%, fast -54.510%, owned -38.850%, tree -37.999%;
100k -12.779/-51.805/-36.475/-36.742%. Exact parity. 1M still active.
100k median B/official/Qt ms: header 55.155/45.734/45.513,
fast 783.540/181.128/171.142, owned 1773.817/478.037/2734.312,
tree 1794.602/511.097/2768.644. Differing validation scope remains
explicit; no general competitive equivalence claim.

4ce1117 adds ONLY test and benchmark changes to 0704123. Expanded
independent material matrix: 36 predicate/window/scope/numbering
combinations, all 112 fixture records, exact ID and total parity
against shared executor, prepared and unprepared. Batched filtered
opening count, exact fingerprint includes the count, 256 repetitions
for short rich path and 3 for dense 25k date selection; fresh paired
metadata runs against both d99f0de and 842e870. Re-run exact final
source independent SI5 and 5M/10M qualification. No production
behavior changes; no acceptance or freeze claim before results.

### Immutable candidate checkpoint and handoff hold

4ce1117 strict 48352990652 passed, expanded material matrix included.
All eight independent SI5 suites 48353002878 passed. Historical
48352991143, legacy 48352991054, metadata 48352990982 passed; runtime
5/6 completed, Intel macOS pending. Exact source capacity smoke passed,
5M/10M running. Previous capacity full pass on f724b6a retained.

Rich batched date-opening diagnostic 48352988326 vs 842e870:
date opening +7.039%, A/A2 +1.636% (12.499 -> 13.526 us).
48352996315 vs d99f0de +2.131%, A/A2 -1.040%
(9.845 -> 10.083 us). Both exact parity. Residual difference
reproduces, cannot be waived as timer noise. Other four metadata
medians all improved on both rich runs. 25k jobs active.

Owner requested freeze. Annotated tag phase1-freeze-candidate-20261209
published at 4ce11174ba358ebaa87556e4e4f687baff32349c.
Immutable checkpoint only; NOT qualified acceptance or release.
Cargo.lock SHA256
9f1a2632270bdb88afdb122606ae1333f6844dc355418f70f43de4c6da462b45.
Do not move tag. No Room 2 implementation authorization.

242644e separate final narrow correction: date-filtered opening
count tests packed native date directly before body read, removes
name-view construction on rejected rows; same checked replay,
certified negative pruning, cancellation and count semantics.
Prepared/unprepared date/event-date, positive/negative, range
parity with existing row traversal and statistics on geometry.
Targeted paired diagnostics and query qualification submitted;
strict and other CI pending. No claims of improvement yet.
Once verified, establish a new accepted tag, preserve earlier
candidate tag, and hand off ONLY independent reviewer-approved
sanitized manifest and accepted exact commit. No raw restricted
Room 1 materials accessed. ChessDB official registry integration
remains a separate production release gate.

### Response to interim independent Phase 1 review (F1–F6)

2026-12-09 17:21 UTC. Retain CONDITIONAL verdict, not accepted.
242644e strict 48354627754 93 passed, 2 ignored, six platforms
48354627726 passed. Final query and metadata suites both 2/2
passed exact fingerprints. Rich repeated date-opening -32.04%,
A/A2 +0.20%; end-to-end -14.60%. Dense 25k end-to-end -0.97%,
but repeated diagnostic +2.06% (A/A2 -0.19%, 162.695 ->166.101ms).
Earlier 4ce1117 batched 25k diagnostics +1.01% vs 842e870 and
+3.27% vs d99f0de. F1 remains open; no regression waiver.

Narrow count-only candidate 03f8f2bf7d82db36fa444190055e47f9a6a9e9e1
uses existing checked traversal, same pre-move and terminal
positions as continuation-bearing first5, no row construction,
periodic codec cancellation plus final cancellation, identical
decode-error mapping; prefix only for previously certified
immutable bodies. Tests compare first5 and boolean result on
valid and malformed suffix/variation bodies, cancellation,
and existing prepared/unprepared date opening parity.
Strict 48361058770, metadata 48361057625, query 48361064660
submitted. No measured improvement claim.

F2: 48353010199 smoke passed, 5M/10M still running on 4ce1117;
earlier f724b6a complete capacity evidence retained. Scope is
standard games, no variations. Independent high-offset tests
are separate: exact 242644e strict log 48354627754 explicitly
passes source5::tests::full_source_reads_actual_sparse_high_offset
and source::tests::si5_sparse_high_offset_bounded_read. Both
author sparse SG5 at 2^32+131072; full source read verifies
actual row offset and bytes; bounded member test verifies two
decoded moves, allocation limit, out-of-range rejection and
unchanged file stamp. Historical 48130629021 is documented;
latest strict log is direct evidence. 10M SG5 is not >4GiB.

F3 preliminary implementation-side inventory, NOT independent
clearance: driver5::tests::shared_variant_queries_match_owned_native_board_replay
compares exact IDs/counts/witness plies/continuations against
owned board replay for both scopes, parallel 1/2/4/8, prepared
and unprepared exact search, opening stats/count/full and
resumed pages, ranked date page totals, initial annotations.
Geometry is not a rich nested-variation corpus. Material matrix
covers 36 simple count/window configurations, prepared/unprepared
IDs and totals. search::tests covers initial/terminal and branch
exclusion, sibling persistence, material transition, annotation
scope, fused Boolean error order and witness branch paths on
legacy fixtures. examples/scid5_material_bench includes mirrored
pawn persistence and material difference, with count parity;
this is not an independent expected-ID/witness oracle. Need
reviewer cross-test reconciliation of mirrored, difference,
alternative, excluded pieces, pawn masks, rich SI5 branch
witnesses, combined conditions and exact ranking. Do not infer
coverage from a function name or benchmark count parity.

F4 independent full production delta and certificate consumer
audit still required. Candidate tag remains unchanged.
F5 full 48337039816 all five tiers passed, earlier f724b6a.
1M paired header -12.735%, fast -50.788%, owned -36.191%,
tree -35.384%. B/official/Qt ms 439.634/362.709/369.928,
6290.234/1399.641/1326.656, 14065.883/3770.178/21307.223,
14427.220/4055.200/21361.836. Different validation and
materialization scopes; gap remains Phase 2 scope.
F6 retain these receipts and exact source attribution; no
claim that 03f8f2b is accepted. No restricted materials read.
