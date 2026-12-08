# Native performance refinement, before official ChessDB release

Pinned dependency remains 9412b8235a686c595d1a83fb1b1b500db6112d20.
No public API freeze or dependency upgrade is implied. Scope is SI3 read
and SI4 read/create only. SI5 remains deferred.

## Recovered gates

Six-platform native interchange 48012278515 passed all 36 SI4
producer-consumer pairs (72 database checks) and 12 historical SI3
database checks. Exact physical and logical fingerprints agreed.
Native runtime, historical SCID3 and independent SCID4 conformance
at 385b3df passed. Comparative 48011190082 passed, including exact
ranked parity for 14 first/resumed sort workloads at 100k. Four
ranked timings slightly favor shared reference (up to about 1.7%);
do not declare a regression waiver. At 100k, prepared folded-name
accelerator build 2.781 ms, retained 1,334,360 bytes. Player first/count
1.366/2.700 us vs generic 1932.459/10473.485 us. Event first/count
0.785/1.935 us vs generic 4.130/5894.482 us. Build excluded from
page timings but query name resolution included. Raw evidence retained.

## Compact annotation membership

Old path-aware scanner retains 24 bytes per target on 64-bit platforms,
plus path and branch buffers. Membership-only scan now retains one byte
per target, with no full path/ply buffers. It uses the same ChessDB
Compiled/Scan primitives, same native structural validation, and skips
decoding comment text when no predicate demands it. Scope-only internal
attachment adapters use empty vs nonempty path and placeholder ply:
these are never emitted as portable occurrence locations. The pinned
matcher only observes the supported scope categories, not actual
location. Re-audit on official ChessDB integration; if semantics change,
use the true path-aware route or an independently usable scope primitive.
The former implementation is retained only as a benchmark reference
in examples/support. Witness and owned logical traversal retain actual paths.

Local 1339-game, 21 rotating pairs, exact per-record Truth/error parity,
zero decode errors:
- any text: compact 14.344 ms, path reference 14.662 ms.
- absent text: 14.400 vs 14.712 ms.
- mixed scopes: 14.748 vs 14.965 ms.
Small gain and substantial target-memory reduction; no extrapolation.
Earlier local diagnostic had greater gains but noisy measurements.
Hosted authored, rich and held-out corpus plus 1k/25k/100k real-game
benchmark comparisons added. Raw local observations retained.
The benchmark includes comment decoding and matching, not query planning.

## Native scalar projection and shared sorting

Elo-only packed-word projection avoids routing through general rating
kind conversion; all 65,536 words agree with the typed rating path.
Non-Elo and invalid native codes remain distinct missing/undecodable
facts. Game date loads the game-date bits directly, not both dates.
ChessDB still owns date validation, sort keys and cursor contracts.
Local same-binary 1339-game ranked comparison: all fourteen first and
resumed workloads matched, native collector faster by 1.066x-1.205x.
This does not isolate the scalar revision's effect; both collectors use
the optimized projection. Hosted comparison and large-corpus recheck
needed before judging ranking improvements.

## Million-game qualification

New hosted workflow uses the same checksum-pinned 2015-11 CC0 source
archive as CBVault's corpus manifest at f5f96039b8bbb6dfca980b5ea7d5990d5868d616.
Select first 1M unmodified games (not the annotated CBVault recipe, so
do not claim paired cross-format parity with that generated corpus).
Official SCID produces native SI4 independently. Baseline fbe9adf and
candidate compile in separate target directories with identical compiler
and release settings. 30 randomized A/A2/B process rounds per
physical/windowed decode workload, exact full mainline stream hashes,
counts, input file fingerprints, retained samples and p95.
Separate header/page/rank/exact diagnostics at million scale.
No large corpus copied to aiserver. No passing claim until actual
results are inspected. A credible regression remains open.

## Handle-lifetime accelerator
The earlier accelerator was session-local, which undermines practical
application adoption: a fresh scoped read for every page would discard
the arrays. The immutable database handle now owns one OnceLock of
native posting and folded-name arrays. Explicit preparation is budgeted
and cancellable. A nonblocking admission lock prevents duplicate
construction, returns Busy when another build is in progress, and is
not taken by queries. Unprepared queries still work during preparation.
No persistent sidecar or file mutations. Reopening starts with no cache
and a new snapshot. Source-stamp checks remain at read boundaries.
No automatic build or dynamic eviction policy has been introduced.

Local 1339-game real session diagnostic, 31 interleaved pairs, exact
IDs/count parity, includes session stamp checks and query preparation:
event first page 217.188 us unprepared vs 13.001 us cached;
event count 217.337 vs 12.588 us. Build 269.169 us, retained 42,272 B.
Preparation is measured separately. A session per request is used in
both arms; the cached handle is prepared once. Tests cover failed budget
admission, concurrent admission, repeated prep, cross-session reuse
and reset on reopen. This is not an end-to-end open-from-disk latency
claim. Hosted 1k/25k/100k benchmark now includes actual scoped sessions.
