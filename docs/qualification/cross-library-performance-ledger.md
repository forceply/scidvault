# ForcePly cross-library performance transfer ledger (WIP)

Owner request 2026-12-08: all native libraries advance together.
Every reusable finding must be investigated against the recipient's
existing implementation, with exact source revision, independent parity,
paired A/A and A/B, allocation/memory and build versus steady-state cost.
Do not assert transferred speedups before the recipient qualifies them.
No public release or changes to the active ChessDB third-party review.

## Live sibling OpenSpec proposals

All use the isolated branch/change `openspec/share-native-performance-findings`
and remain WIP. Update these same proposals when new applicable evidence
arrives; do not create duplicate changes for each finding.

| Repository | Proposal commit | Base |
| --- | --- | --- |
| [ChessDB](https://github.com/itshak/chessdb/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 566e4a006377ab04802ba803cbca6b511722bc70 | 42d3ff7 |
| [CBVault](https://github.com/itshak/cbvault/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | a88cbe706ee8ca66537cd87423ac6774b4901bb6 | fa7e011 |
| [PlyByte](https://github.com/forceply/plybyte/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 70dc002da597a2715052719faef39ed4baa54419 | de40562 (review consolidation; main is initial commit) |
| [GigaChess Rust](https://github.com/itshak/gigachess-rs/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 84128a60558598eaa4000167e845f5ab9aa0ce48 | ece6670 |
| [PlyBridge](https://github.com/itshak/plybridge/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 8d16ed2a4faa15df5773d2ac49001670372a60bb | 5c0a724 |

## Findings

- F01 compact annotation membership, demand-directed text: shared
  matching semantics, native scope representation. ChessDB should
  evaluate a genuine scope-only observation primitive rather than
  placeholder paths/plies. CBVault/PlyByte must preserve unresolved
  attachment and actual witnesses. 609d077 independent run 48014570927:
  rich 1k any-text 31.080->27.834 ms, absent-text 39.969->38.516 ms,
  mixed scopes 44.765->42.867 ms. 100k run 48014570922: 391.374->377.300,
  402.290->391.588, 413.059->405.212 ms; no result or error discrepancy.
- F02 native packed metadata projection with shared facts, calendars,
  sort keys. 65,536 rating words parity. 100k rank 13 of 14 workloads
  favor native, strongest first page 1.244 vs 1.223 ms: still investigate.
- F03 folded dictionary and CSR, immutable handle lifetime. 100k real
  session event first 15.734->12.599 us and count 5961.539->12.189 us.
  Mutable LMDB snapshot invalidation is driver-specific; do not reuse
  across generations. PlyBridge should retain handles, avoid reopen.
- F04 native cancellation boundaries and compile-time uncancelled loop.
- F05 castling geometry: consumer slot-map defect, no GigaChess defect
  claimed. Check canonical MoveEvent facts and avoid redundant work.
- F06 bounded collector and separate count/rows/stats. No automatic
  shared collector adoption, preserve cursor semantics.
- F07 new positive two-clause name intersection: use smaller posting
  list and monotonic range advance, no materialized full list, no
  extra persistent index. Applicable to CBVault/PlyByte if not already
  covered; exact membership and cursor semantics remain shared.
  Local synthetic 256-row differential: same/different/absent players,
  event conjunctions, conflicting events, deleted and missing names,
  count-free first page, resumed whole total and count. Local tests
  passed. Synthetic metadata-only 100k diagnostic, 31 alternating pairs:
  both-player 4711 matches, first 92.843->2.347 us, count
  18.949->0.041512 ms; player-event 3599 matches, first
  203.134->3.622 us, count 16.966->0.119253 ms.
  Full result enumeration and cursor parity. Generator
  scripts/comparison/generate_header_fixture.py; raw evidence
  docs/benchmarks/evidence/header-intersection-synthetic-100000.json.
  Real corpus performance pending; no speed extrapolation.
- F08 benchmark corpus representability: SCID4 has a 524287 unique-site
  ceiling; first million Lichess import failed (48014138446, error
  code omitted by old oracle harness). Likely unique game URL ceiling,
  not confirmed cause until projection receipt. New explicit benchmark
  Site projection with retained source prefix hash, counts, changed
  row count; no silent production normalization. Reuse the projected
  input across formats if comparing; no comparison against unmodified
  or separately annotated corpus claimed.

## Update discipline
F07/F08 recorded in CBVault, PlyByte, ChessDB and PlyBridge WIP designs;
all five exact remote proposal branches fetched and strictly validated.
GigaChess remains F05/replay-focused. New future evidence must update
these same changes and ledger; do not alter reviewed implementation
branches. No implementation approval implied.

## 2026-12-08 follow-up experiments (not enabled)
F07 real 100k comparison 48017187337 at 38fd0b9: both-player
one match, first 10.707 ms -> 4.375 us, count 10.660 ms -> 4.328 us;
player/event 143 matches, first 1.955 ms -> 2.876 us,
count 10.652 ms -> 17.749 us, resumed 1.353 ms -> 2.807 us.
Exact enumeration and count; prepared accelerator, selectivity-specific.
Raw evidence retained.

F09 fused annotation/mainline membership: forward physical events into
existing ChessDB ReplayState while the native annotation decoder
collects its tail. Reuse shared matcher, no new query semantics.
Research-only mode; normal Executor remains two-pass. Preserve
header/annotation short circuit and fall back to separate on errors;
restrict experiment to IDs, mainline, and mixed replay/annotation.
Local official 1339 fixture, 21 alternating pairs, exact result/error
parity: any-text AND position 16.390 -> 16.790 ms; absent text AND
16.606 -> 16.885; symbol AND 15.849 -> 16.296; absent text OR
31.671 -> 16.662; negated absent text AND 30.077 -> 16.886.
Do not fuse universally: the old annotation-first short-circuit wins
on selective conjunctions, even when full replay is cheaper if needed.
Future planner must account for selectivity, actual cost and error
precedence. Rich annotations and 100k hosted evidence pending.
Applicable to ChessDB, CBVault, PlyByte only if duplicate replay exists.

F10 replay-verified home-pawn sequence: 9 bytes per standard-start game,
16 departure nibbles plus count. Prefix masks monotonically lose
home-rank pawns; a requested exact mainline position needs its home
mask to be reachable. Unknown/custom starts remain candidates; no
raw index summary trusted, no variation or witness claim. All 1339
official local games agreed with the native stored meaningful sequence.
Build 14.190 ms, retained 12,051 B. Initial 0 excluded, 11.463 ->
11.770 ms (regression); e4 1070 excluded, 11.793 -> 2.218 ms;
d4 443 excluded, 12.407 -> 7.744 ms; c4 1216 excluded,
12.363 -> 1.103 ms; e4-e5 1240 excluded, 11.640 -> 0.827 ms.
No false negatives on those targets, exact results. Research example
only: in-memory body bytes, full prior physical validation, no public
cache. Native handle integration needs immutable source identity,
budget, cancellation, malformed/unknown handling, selective activation,
build amortization, custom starts, historical and independent large
corpora; production must never infer trust from raw index bits.
CBVault/PlyByte should compare with existing reachability summaries,
not assume this layout improves them. ChessDB should evaluate a
small reusable monotonic predicate primitive only if needed and
qualified; no mandatory shared cache or query planner.


F10 extension: certify the existing native signature rather than retain
a copied nine-byte summary. Validate meaningful native sequence nibbles
against replay and retain a bit per verified, active, standard-start
record; unknown, corrupt, custom, mismatched and deleted rows never gain
a certificate. The experimental harness aborts if prior physical replay
fails. Use selected-field accessor, not full header decode. At 1339
records, bitmap 168 B versus 12,051 B (98.6% less retained payload);
build 13.552 ms (derivation plus comparison for both experiments).
Four-way rotated paired diagnostics, exact per-record parity:
e4 unpruned 12.495 ms vs bitmap 2.259; d4 12.552 vs 8.591;
c4 12.084 vs 1.088; e4-e5 12.324 vs 0.828.
Ordinary bitmap pruning of initial position still regresses
11.531 -> 11.910 ms; direct initial existence from verified standard
start plus full physical validation 0.018807 ms. This is restricted
to exact unbounded mainline membership, including initial position;
does not prove continuations, witnesses, annotations, or arbitrary
windows. Research only, no public cache. At million scale one bit per
row is ~125 kB, not a measured end-to-end memory claim. Need actual
source-bound immutable admission and full validation, failed/mismatched
record handling, independent oracle and paired cost/selectivity tests
before automatic adoption. The generic principle applies to existing
native metadata or summaries in other drivers where available: validate
once, retain a compact trust inventory, reuse immutable evidence.

## Follow-up: large-scale qualification and handle integration

Million-game run 48017187185 passed at 38fd0b9: 1,000,000
records, 66,636,922 moves, identical independently compiled baseline
and candidate mainline fingerprints. Source prefix had 1M distinct
Site values; benchmark-only projection to one Site, all rows counted,
verified source/projected hashes. Native physical scan median
3800.543->3807.771 ms, paired B/A +0.43%, A2/A +0.23%.
Windowed scan 3780.200->3786.557 ms, paired B/A +0.08%, A2/A
+0.05%. Near noise; do not claim established speedup or waive
credible regressions. All fourteen ranked workloads exact parity,
native median ahead in each, strongest first 17.044->16.861 ms.
Prepared metadata accelerator 33.310 ms, 13,161,932 B;
both-player count 117.207 ms->16.210 us, player/event
117.332 ms->12.320 us, one and 15 matches. Exact position auto
4233.246 ms vs shared 5045.541 ms. Raw receipts retained.

F09 at 100k: selective any-text AND 462.160->468.709 ms,
absent AND 458.578->467.811, symbol AND 456.857->465.260.
Absent OR 902.690->471.120, negated absent AND
898.710->476.428. Rich 1k any-text AND 67.238->42.574,
symbol AND 66.064->40.957; absent AND 60.468->61.229.
Retain two-pass production default; cost-aware policy unqualified.

F10 at 100k real games, every native summary agreed, 12,504 B
bitmap, build 421.724 ms (in-memory combined experiment).
Verified bitmap e4 419.824->257.381 ms, d4 416.652->107.684,
c4 408.590->18.105, e4-e5 416.767->154.266. Initial membership
395.473->1.551 ms with prior certification. No false negatives.
Rich 1k every native summary agreed; custom starts remain unpruned.

F10 internal driver integration: explicitly budgeted handle-lifetime
OnceLock bitmap, separate nonblocking build admission, complete active
body validation through bounded file window, cancellable. Wrong summary
and nonstandard initial state are never certified; corrupt body aborts
preparation without publishing a partial cache. Deleted rows never
certified. No persistent sidecar, source stamps and immutable-by-contract
scope retained. QueryPages uses positive initial membership and negative
proof only for existing exact unbounded relative mainline IDs
specialization, including count/rank selection; witness and all-var
paths retain original replay. Opening statistics/count/rows use
negative exclusion only, never fabricate continuation or row.
No automatic preparation. Source immutability is contractual, not a
guarantee against external same-stamp changes. Probe decodes pinned
ExactPosition key's documented layout; re-audit during final dependency
integration, prefer independently usable pawn mask primitive if available.
Budget covers retained bitmap, not existing source or bounded scratch.
Tests verify corrupt/mismatched/cancelled record not certified, too-small
budget, Busy admission, handle lifetime, reset on reopen, exact pages
and opening rows/statistics parity. Local 52 tests, strict Clippy.
Local 1339 real scoped file-backed sessions:
preparation 16.948 ms, 168 B, 1339 certified.
Initial exact count 16.095->0.049851 ms; first 0.460->0.021755.
e4 count 14.288->2.574 ms; d4 14.625->10.077; c4 14.256->1.229.
Opening count e4 17.700->3.509 ms; d4 16.172->10.822;
c4 15.115->1.311. Actual scoped operations, preparation separate.
Opening initial still decodes continuations. Larger independent,
100k, million and unprepared baseline regression gates pending;
do not mark release-qualified.

## F11: certificate-gated prefix traversal for opening explorer

After complete immutable-source physical validation, only a prefix is
needed to obtain an exact first mainline occurrence and actual next move.
New codec scan specialization permits successful callback-directed stop
only in the verified path. The ordinary full-scan path is const-specialized
with no early-stop branch; it continues validating even after matching.
Cancellation is distinct from successful stop and scratch is reset on
reuse. Prepared opening traversal uses existing per-record certification;
uncertified, custom and mismatched records use the original complete
scan. No fabricated row, no annotation or witness shortcut. The
certificate remains immutable-by-contract and cannot survive reopen.
This is not an assertion that native body bytes may be trusted without
prior validation. The native prefix still decodes and legally applies
the actual continuation move before returning the row.

Local official 1339 fixture, all records certified; exact per-record
opening row parity (ID, ply, next including terminal) between pruned
full traversal and pruned prefix traversal; 21 rotated pairs:
initial 11.060->0.223 ms, e4 2.200->0.133, d4 7.520->0.388,
c4 1.115->0.463. Both arms use the same exclusion bitmap.
Real scoped file-backed opening count, prepared vs unprepared:
initial 11.838->0.339 ms, e4 12.173->0.196, d4 12.106->0.502,
c4 12.191->0.552; same exact counts and separate row/statistics
parity checks. Preparation measured separately 12.446 ms, 168 B.
Different local runs are not paired revision comparisons. Local 53
tests passed, including empty game, variation, unprepared corrupt-tail
error and cancellation. Strict Clippy passed. Larger benchmarks and
independently compiled unprepared-path regression checks pending.
Evaluate for CBVault/PlyByte where validated immutable/snapshot-bound
evidence permits actual prefix delivery. Preserve transactional
generation, errors, cancellation and witness semantics; do not require
common callback orchestration in ChessDB. Consider independently useful
first-occurrence primitives only if zero-cost.

F11 extension: exact-position membership now also stops at the actual
matching board on certified candidates, after the native summary's
positive/negative proof check. Unprepared, mismatched and custom
records still use complete physical traversal. Exact plan restriction
unchanged. Per-record full/prefix membership and opening rows compared
on all 1339 local records, four targets. Scoped file-backed timings
(11 paired rounds, latest local run): exact count initial 11.005 ->
0.0343 ms, e4 10.992 -> 0.1576, d4 10.958 -> 0.3785, c4
10.990 -> 0.5047; opening count initial 13.318 -> 0.3633,
e4 13.097 -> 0.2032, d4 13.183 -> 0.5279, c4 13.063 ->
0.6067. Preparation 16.900 ms, retained 168 B. Exact count, first
page, opening rows and statistics parity. No claim that differences
between separate local runs isolate code changes. All 53 local
tests and strict Clippy pass. Need independent large-corpus and
unprepared regression qualification before release acceptance.

## F12: reuse exact metadata candidate selection for opening queries

Opening count, statistics and ranked/ID rows previously performed
the same metadata scan even after the handle had prepared postings.
Refactored single-list and two-clause exact name candidate selection
into a borrowed candidate cursor shared by header intersection and
opening traversal. Preserve shared validation before selection, missing
and undecodable fallback, sorted source IDs, cancellation during skewed
and linear intersection, cursor binding, whole-selection totals and
actual continuation rows. No new persistent accelerator or intermediate
result vector. Count-only opening execution now reuses a certified
membership proof or exact prefix membership; it never constructs a
fake row or decodes an unnecessary next move. Unprepared paths still
validate complete bodies.

Local paired official 1339-game fixture with explicit Latin1
interpretation (not inferred source encoding): both arms prepared
reachability; only one prepares metadata postings. One-time postings
build 608.579 us, 92,316 B. Initial opening count: player
1090.89->14.94 us, event 198.33->12.87, both-player
1130.56->19.42, player/event 1102.27->16.90. Each had one match.
Initial opening statistics player 1574.25->47.70 us,
both-player 1123.33->38.38. Complete ID/ranked row enumeration,
cursor/total and aggregate parity. In strict UTF8 interpretation,
player-containing queries returned identical explicit corrupt-metadata
errors; retained error receipts, no silent decoding. Hosted UTF8
qualification rejects unexpected errors. Complete ranked enumeration
through 10k matches, first two ranked pages above that bound.
Local count-only proof: initial unprepared 17.697 ms -> prepared
43.37 us, 1339 matches; preparation 16.335 ms, 168 B. Distinct runs
are not paired revision comparisons.

F13 independent unprepared session regression control: local 30
randomized A/A2/B process rounds, independently built fbe9adf baseline
and candidate with same compiler, LTO off/codegen-units 16/jobs 2.
Exact digest of counts, continuation aggregates, first opening rows
and exact query IDs; pre/post source hashes agree. Paired B/A:
exact count 0.9671, opening count 0.9698, opening statistics 0.9553,
opening first 0.9681, exact first 0.9622, metadata count 1.0193.
A2/A metadata 0.9941; candidate metadata p95 290.070 us vs
baseline 416.820 us. Small median metadata regression remains open;
no waiver from local evidence. Raw samples retained. Add same
independent control to real 100k comparison. Million-game gate
remains explicit milestone/manual plus scale-harness changes, to avoid
duplicating expensive full-scale runs on every source edit.

Earlier independent integrated-reachability run 48023946626
passed; rich 1k exact count initial 18.508->0.0245 ms, e4
18.544->2.276, d4 18.488->2.793, c4 18.511->2.721.
Three of five authored games certified; custom starts retain fallback.
Prefix candidate independent conformance 48025555796 passed.
F12/F13 local test and lint gates pass, larger performance qualification
pending. Transfer candidate-selection reuse and separate count proof
to CBVault/PlyByte/ChessDB WIP, evaluate existing equivalents first.

## F14: bounded parallel exact-count replay (experimental, explicit)

Recovered prefix qualification 48025555550 at d3fc979: all 100k
records certified, preparation 416.647 ms, bitmap 12,504 B.
Real file-backed exact counts initial 390.337->0.726 ms,
e4 416.230->29.295, d4 413.289->11.758, c4 403.062->6.686;
exact parity. Opening count e4 447.523->35.415 ms.
Independent SCID3/4 and six-platform runtime at d3fc979 passed.
Latest filtered-opening candidate 1a57d70 independent conformance
and six-platform runtime passed; its larger comparative and scale
runs remain pending.

Parallel count experiment: share compiled ChessDB plan and immutable
source; contiguous ID partitions, independent executor scratch and
1 MiB positional read windows, scoped threads, 2 MiB stack reservation
per worker, explicit 1..8 worker ceiling, at most one parallel count
admitted per handle. No whole-corpus body load, no intermediate ID
vector, no shared mutable matcher. Native membership helper reused
by ordinary and parallel count, no duplicate evaluator. Counts
reduced in source-range order, first data error in serial order,
all workers joined on failure, cancellation checked across workers.
Cheap metadata and prepared exact counts retain serial fast paths.
No automatic activation, no parallel first-page/ranked/witness
claim. Per-handle admission is not a process-wide resource limit;
window and stack bounds exclude decoder/plan scratch, actual RSS
qualification still required. Windows serialized positional read
lock may reduce parallel scaling; qualify before enabling by default.

Local 1339-game file-backed sessions, host reports 8 available logical
CPUs, 21 rotated pairs at each of 1/2/4/8 workers. All counts equal:
exact 267, 13.048/6.683/5.390/4.298 ms;
all variations 267, 18.900/9.802/7.875/6.311;
material 651, 15.504/7.953/6.889/5.236;
persistence 634, 19.504/9.693/7.702/6.430;
annotation 4, 17.347/9.160/6.853/6.138;
annotation OR position 269, 36.591/19.234/14.796/11.792.
Worker creation and session checks included. This is count parity,
not a new witness/row qualification. Local error-order test compares
distinct malformed bodies with invalid offsets and serial result;
invalid worker bounds, Busy admission, already-cancelled request
and prepared exact serial fallback covered. 54 tests, strict Clippy.
Raw evidence retained. Hosted 1k/25k/100k and independent rich
fixtures added. Future: measure RSS/CPU, cancellation during active
work, platform-specific file-read behavior, worker startup vs pool,
and independent unprepared-path regressions. Do not equate eight
logical CPUs with eight-fold speedup. Transfer experiment principles
to ChessDB, CBVault, PlyByte; inspect existing bounded worker
execution before adding anything.

## F15: parallel validation directly into the final bitmap

Keep the serial default and explicit 1..8 worker preparation experiment.
One final budgeted bitmap allocation split into disjoint word-aligned
slices; no per-worker copies, atomics, merge buffer or second evaluator.
Both modes share verify_signature. Worker-local windows/decoder scratch;
parallel preparation shares the per-handle admission gate with parallel
count. Ordered joins, cancellation, failure discards entire provisional
bitmap, publish only after complete validation. Tests compare every bit
across 193 records, deleted and wrong-summary cases, 2/4/8 workers,
insufficient bitmap budget, busy admission and malformed body failure.
Local 1339 real records, 21 rotated rounds with fresh handles (opening
excluded, scoped preparation included): 1/2/4/8 workers
14.6969/8.9674/6.6660/5.7210 ms; 168 B retained in every case,
1339 certified, initial/e4 counts 1339/267 identical. Actual RSS,
during-work cancellation, large corpus and cross-platform scaling remain
open. Existing F14 independent correctness/runtime at 6138fb6 passed.
No automatic policy.

## F16: metadata authority and sparse coverage

ChessDB review-remediation 646e954 rejects inline scalar metadata
prototype 8cb7935: PlayableRecord 672->712 B, scalar-only stream
allocations 100000->0 and latency -19.63%, but bare bulk +7.72%
(first measurement; repeat inconclusive). Agree with no premature
adoption. Preserve native physical layout independently of owned
Rust representation; evaluate borrowed exchange and compact optional
scalar payload. ScidVault native typed selected-field metadata requires
zero allocator calls in historical 1339 fixture; see metadata review.

Concrete duplicate Elo defect under old pin: logical_reader was
copying ordinary Elo into Header and AdditionalMetadata.ratings.
Remove redundant supplemental Elo entry; canonical owned rating
still resolves to Header. Local test asserts no supplemental
vectors for Elo-only record and rating remains 2400; export/reopen
parity. No measured allocation/throughput claim beyond avoiding
redundant pushes. Further issue: native rating(word,kind) reports
Missing for a known nonstored kind, while old owned AdditionalMetadata
rating() maps absent vector entry to Unsupported. Review native
coverage for arbitrary unknown/custom kinds as well (native currently
returns Missing on nonmatching known raw rating). Need compact rating
domain/coverage and one value authority, with explicit states;
do not fill every absent kind with heap-backed vector elements merely
to preserve facts. Unknown/malformed raw rating must not be treated
as absent; owned projection currently refuses these. Re-audit all
facts during official ChessDB migration, including date, count and
text. Generalized accessor implemented in ChessDB 6c7d7e4; retain
current dependency until owner approves official release. Do not
patch candidate branch or introduce compatibility aliases.

## F17: bounded name resolution for unprepared exact counts
Avoid repeatedly normalizing the same event names during a full
unprepared count. Resolve with canonical text semantics once, scan
native active IDs, preserve undecodable/ambiguous/invalid-ID fallback.
No persistent acceleration. Conservative event-name cardinality <=
records/8 gate; local synthetic 100k, 35324 matches, 31 pairs:
reference 9.181372 ms, native 1.680098 ms. Real-corpus A/A/B pending.
Previous 100k independent run 48027946914 reproduced the small
metadata-count regression (B/A 1.01777); all other five cells improved.
Do not close regression until hosted paired results. See
pre-chessdb-release.md for integrity and robustness work.

## F17 closure and F14/F15 hosted scaling
100k run 48039216731 exact fingerprints: metadata count paired
B/A 0.263416 vs A/A 1.002251 (6.387->1.687 ms); earlier
replicated +1.8% regression closed for this workload. Four logical
CPUs: all six parallel count cells best at four, eight workers
slower; exact 428.955/215.788/166.204/174.094 ms, mixed
1093.966/544.121/433.863/441.876. Parallel preparation
427.035/214.489/168.499/175.851 ms, identical 12504 B.
Million integrated preparation 4504.464 ms, 125000 B;
exact e4 4444.905->264.742 ms, c4 4297.850->84.209 ms.
Evidence supports hardware-aware bounded policy, not fixed 8.
Native writer comparison 48039216849: all own logical outputs
equal; Brett plain comments mismatch and rich writer failure,
no valid speed ranking. See pre-chessdb-release.md.


## F18 and hosted resource closure
Run 48099904798 measured count at 1/2/4/8 workers on 100k
607.595/306.494/247.071/255.230 ms and RSS
9156/10176/12344/16444 KiB; preparation
607.815/303.617/258.769/263.208 ms and RSS
9168/10180/12280/16304 KiB. All eight deadline tests cancelled
and retried successfully; no partial cache, source unchanged.
F18 incremental record size bound before tag/NAG accumulation,
cancellation during large lists, scratch reuse on rejection.
Hosted Rust 48101825772 and storage-full 48101825741 passed.
Independent native writer A/A/B and Scid vs. PC 4.27 gate pending;
see v0.1-preintegration.md. No performance ranking for unequal outputs.


## F16/F18 recovered qualification
Native rating coverage corrected in acaf007: seven supported rating
kinds; unsupported kinds rejected by capabilities and borrowed metadata.
Supported absence and undecodable values remain distinct. Owned coverage
requires official ChessDB. Hosted tests pending at that revision.
Writer paired gate 48102222950: all 180 samples exact physical and loss
receipt parity, source unchanged. Copy B/A 1.005268 / 1.008413 (25k
plain / 1k rich), A2/A .999404 / 1.003289. Central observed baseline
ratio spread .989768–1.008749 / .990630–1.017628. No material regression
established by this run; small positive median shifts retained for
repeat on final integrated revision. All three output files matched.
Scid vs. PC 4.27 headless independent read and copy-reopen gate
48102639907 passed 1005 games, 241448 moves, 51888 variations,
177240 comments, 184205 NAGs. Own 25k writer passed 48099904722,
Brett 134 comment mismatches per sample; no competitive speed ranking.
