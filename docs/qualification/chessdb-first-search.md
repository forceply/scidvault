# ChessDB-first search integration — development checkpoint
ChessDB candidate: 1daca4c1aa166683f19807f2b9f462ec7afc7703
(implementation/universal-scid-conformance); GigaChess 0.4.1.
Normal manifest dependency, not a feature-gated alternate API. The crate is
still publish=false. Internal search capabilities are not release promises.

Reuse: ChessDB's ReplayPlan, ReplayState, ExactPosition, metadata facts, rating
kinds, ECO scheme, move labels, branch-local persistence, and material transition
cache (shared CBVault-derived implementation). Compare CBVault candidate
53cfc949a079ca324b47cb585b011c96608ded10, query/native.rs and bridge/annotation_view.rs:
borrowed replay and prefix save/restore are adapted as a native SCID event
adapter. Brett 61cf21fa7f9a05f7031df5287e20b04741d9a7be remains the source of
audited format-specific codec/writer techniques; its postings and accelerator
are candidates, not implemented here. No GPL oracle code linked or copied.

Shared plan validates every leaf first. General queries use shared execution;
automatic mode specializes simple Elo predicates and unbounded relative
mainline exact existence, retaining ChessDB ExactPosition and Fact/Truth
semantics. Single mainline material existence uses the shared transition cache.
Forced-shared mode is retained. Native Board96 endpoints are borrowed from
decoder state. No owned game, PGN conversion, or duplicate public query model.
Physical variation events map to canonical branch paths; prefix persistence
is restored on branch exit. Targeted tests exercise siblings, material,
metadata missing/undecodable and short-circuit parity.

## Preliminary measurements
Official 1,339-game fixture, same-host release, 11 interleaved samples:
both ordinary Elo >= 2000, 981 exact matches, median per scan:
full native decode 26.579 us, raw fields 7.178 us, typed shared view 7.459 us,
generic compiled 41.775 us. Zero measured allocations.
Exact e4 membership, 267 matches: initial shared 16.478 ms versus native
10.956 ms; borrowed endpoints 15.246 versus 10.994 ms; automatic comparison
15.043 ms forced shared, 10.989 ms automatic, 12.324 ms standalone native.
Zero measured allocations. Do not infer automatic is faster than standalone
native from this small noisy run; both use the same matcher. No established
A/A noise envelope or large-scale performance gate yet.
Raw reports: docs/benchmarks/evidence/*1339.json.

## Independent qualification
Run 47941187292: 1,000 independently generated games, 241,427 moves, 51,882
variations, 177,221 comments, 184,200 NAGs, exact normalized oracle parity;
byte-identical body reconstruction and independent SCID reopen/export.
New independent hosted search workload checks 11 query masks per game against
Python-chess replay on authored, rich and held-out corpora. Hosted results
must be inspected before acceptance. Public query API, occurrence witnesses,
annotation semantic predicates, accelerators, arbitrary logical export,
SCID3 real fixtures and SCID5 complete support remain unqualified.

## Bounded sequential I/O
A session-local window borrows body slices without per-record I/O or copying;
configurable 128 KiB–8 MiB, 1 MiB in the diagnostic. Random record access
retains the positional path. Refill failures invalidate the cache; the
window cannot escape its immutable read session. Windows file-position
access is serialized per source. Boundary-crossing, backwards access,
out-of-range offsets and allocation limits are tested.
On the same 1,339-game official fixture, 12 interleaved fresh-process
warm scans: whole-file buffered 12.800 ms, positional 14.357 ms, windowed
13.226 ms. Exact mainline hashes equal and move/game counts equal.
The window costs about 3.3% versus whole-file memory on this small fixture,
and reduces positional latency about 7.9%. Large-file and parallel scaling
remain to be qualified. See windowed-source-1339.json.

## Independent query qualification and annotation integration
Run 47946295269 at 288aaa5 passed 33,055 record/query comparisons
(5 authored, 1,000 rich, 2,000 held-out real games; 11 queries).
Evidence in evidence/47946295269. All six native runtime targets passed.
The owner deferred Lumbra's Gigabase because publisher editions differ;
use matched CC0 corpora instead. Annotation search now uses ChessDB
Compiled/Scan, borrowed comments and NAGs, canonical variation paths
and reusable scratch; all requested annotation leaves share a traversal.
Known text with invalid UTF-8 is not silently replaced; text matching is
Unknown while kind/presence remains known. Incomplete or malformed framing
is an error, not negative membership. Structured clock/eval/graphics
interpretation and record-scope predicates are not advertised.
Mixed annotation/board queries can require two native traversals; optimize
only after parity. The hosted oracle now includes nine annotation/mixed
queries in addition to the eleven position/material queries.
Local exact-position diagnostic after integration: 1,339 records, 267
matches, 15.153 ms forced shared, 10.953 ms automatic, 11.052 ms native,
zero timed heap allocations. This is not a formal paired revision gate.

## Player/event CSR prototype and competitive benchmark
Brett's pinned accelerator design (MIT, src/scid/accelerator.rs) uses
CSR postings, and CBVault resolves name identities before hot scans.
ScidVault implements an original two-pass dense-count CSR builder with
bounded temporary storage, duplicate-free either-color player lists,
active-only selection and checked IDs. No sidecar or external mutation.
ChessDB Needle/fold_into resolves text once per native name, refusing
undecodable name inventories instead of silently changing semantics.
The historical local SCID fixture contains invalid UTF-8; no comparable
text timing was accepted on it. Candidate integration into the shared
query planner is pending qualification. No unqualified public accelerator.
New hosted comparison materializes exact sorted result IDs across
forced-shared scan, resolved-ID scan, CSR and Brett's actual accelerator,
with separate build/open/name resolution costs. 1k, 25k, 100k matched
CC0 tiers, ASCII uniquely resolved player/event, seven rotated process
rounds, 31 repeated queries each. No competitor claim until results pass.

## Annotation qualification and occurrence evidence
Hosted 47947974647 at 5c7b027 passed 60,100 exact per-record membership
comparisons (20 queries, 3,005 games) including nine annotation/mixed
queries. Retained artifact evidence in evidence/47947974647.
The shared executor now returns borrowed ChessDB Witness slices, both
FirstWitnessPerClause and AllWitnesses. Membership-only specializations
are disabled for witness projections; a definitive positive header
or annotation decision must not suppress positive existential evidence.
Local tests check variation paths, next moves2 word, persistence start,
source ID and positive witnesses under a trivially true OR. Independent
hosted witness oracle compares canonical paths, ply, next move and
persistence start on authored, rich and held-out corpora. Its result is
not yet qualified. Public paging/witness session integration remains open.

## Native-first execution refinement (owner decision)

Supersedes the earlier preference for shared generic execution by default.
Native planning and execution belong to the driver; shared semantic
primitives and portable contracts remain authoritative. Generic execution
remains the differential reference/fallback. No final API/feature freeze.

### Completed previous checkpoint
Run 47948904183: independent occurrence parity, 255,775 all-witness and
3,679 first-witness results over 3,005 records. Evidence in
evidence/47948904183. Six-platform runtime, lint and metadata gates passed.
Run 47948521386 at a44ba2f: exact ordered IDs for both player and event
workloads at 1k/25k/100k, four execution modes. At 100k:
- Player (143): shared 9.961 ms, resolved 357.839 us, CSR 30 ns, Brett 70 ns.
- Event (34,446): shared 5.891 ms, resolved 796.745 us, CSR 1.102 us,
  Brett 9.184 us. CSR retained 1,217,724 bytes; build medians 1.775–1.846 ms.
These are warmed lookup-only timings with pre-resolved IDs. Brett performs
deduplication and uses a cached sidecar; its name resolution is faster for
these selected keys. At nanosecond scales timer floor dominates. Do not
claim these ratios are end-to-end search speedups. Raw reports in
docs/benchmarks/evidence/47948521386-full-with-brett.

### Calendar and ordered native page candidate
Experimental ChessDB pin 9412b8235a686c595d1a83fb1b1b500db6112d20
contains the coordinated score migration, CompiledDateRange and optional
reference execution. Reference feature remains enabled. The separate
award-method experiment f64ca31 is not merged into this pin. SCID cannot
establish forfeit/ordinary distinction from its score field alone; no
inference from empty movetext. No bye support claimed.

Native packed game/event-date extraction invokes evaluate_parts without
constructing a metadata view. All 43,008 generated native/shared
calendar comparisons pass; covers missing, malformed and partial dates,
leap years, event dates and negation. Native ordered header engine accepts
the same validated ChessDB query and PageRequest, bypassing generic
plan/ranking for supported date and unique resolved positive
player/event shapes. Reuses CSR arrays; query resolution remains included
in end-to-end timing. Ambiguous text identities, invalid UTF-8 and other
shapes use reference fallback. Count-free pages stop at limit+1, exact
counts cover the entire selection; bound cursor to supplied immutable
snapshot and query. Internal only, not a public snapshot guarantee.

Local release fixture (1,339 records, 20 rotating pairs, complete scan,
median us): game date reference 48.751, automatic 29.599, typed primitive
29.300, packed 20.758; event date 65.764/22.777/18.658/12.118;
negated game date 54.290/29.991/29.062/20.511. Exact membership/errors
agree. Local page diagnostic (31 pairs, query prep included):
date first 2.713 vs 1.000 us, resumed 2.759 vs 1.040 us, exact count
47.258 vs 19.430 us; event first 172.890 vs 64.073 us; count
172.356 vs 63.515 us. Date total 1232, event total 1. The historical
fixture has undecodable player names, so no player page timing on it.

Local revision control against 734dc12: 30 randomized pairs,
same mainline fingerprints; physical decode paired median ratio 0.99234,
windowed 0.97413. Exact search A/A2 and A/B, 10 randomized process rounds
with 11 samples per mode; 267 matches and zero allocations each:
automatic A/A2 0.99974, A/B 0.99784; standalone native 1.00420/1.00119;
forced reference 0.99948/0.99791. Not a final regression gate; no large
corpus or source-identical rebuild control in this local run.
Raw reports calendar-native-1339.json, header-page-local-1339.json,
calendar-revision-decode-1339.json, calendar-revision-exact-1339.json.
Hosted comparison and independent conformance extended with packed
calendar and end-to-end page parity/benchmarks. Candidate remains
unaccepted for release until those results and larger controlled
regression gates are complete.
