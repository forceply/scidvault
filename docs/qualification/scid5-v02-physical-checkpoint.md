# SCID5 v0.2 physical checkpoint

## Accepted scope and pins

The isolated v0.2 branch started at 2b3f305. The v0.1 integration branch
remains at 7fddfa3 and has not been accepted or published; keep the current
development dependency pins until its official shared-contract migration.
There is no production SI5 dispatch, and SI5 creation/mutation is unsupported.

No new third-party implementation was copied. Rechecked the existing MIT
codec_scid5.h pin (benini/scid 4a0d935680980ef135db089d7292bac18f76b1ca):
56-byte rows, typed varints, 47-bit location, 128 KiB block constraints,
and prefix-concatenated database-info keys (type, description, autoload,
flag1 through flag6). Known values are last-write-wins; unknown entries
remain raw evidence. The physical reader retains duplicate sequential
name entries; independent duplicate-name producer semantics are pending.
No clean-room or difficult original format research initiated.

## Qualified checkpoints

1a84374: Rust checks https://github.com/forceply/scidvault/actions/runs/48130629021
passed (61 tests, 2 ignored), including native replay at a Linux sparse
SG5 offset beyond 4 GiB and a hard per-record read bound. The source's
file stamp and content were checked; the diagnostic reader uses retained
read-only handles rather than loading the entire SG5.

f6f4c4ff6800b6723533f48a1cdf62ef26b4c99d:
- https://github.com/forceply/scidvault/actions/runs/48132386806:
  fmt, strict Clippy and locked Rust tests passed, 63 tests, 2 ignored.
- https://github.com/forceply/scidvault/actions/runs/48132419351:
  independently authored (5), rich (1,000) and geometry (112) records
  all passed against original input and official reopened export.
  Source companion checksums remained unchanged.
  Machine-readable receipts: qualification/scid5/48132419351/.
- https://github.com/forceply/scidvault/actions/runs/48132386750:
  deterministic native parser robustness passed (existing coverage,
  not yet complete SI5 fuzz qualification).
- https://github.com/forceply/scidvault/actions/runs/48132386767:
  proposed metadata projection passed (existing generation).

| Case | Records | Chess960 | Moves | Comments | NAGs |
| --- | ---: | ---: | ---: | ---: | ---: |
| Authored | 5 | 0 | 21 | 19 | 5 |
| Geometry | 112 | 112 | 336 | 336 | 112 |
| Rich | 1000 | 0 | 241427 | 177221 | 184200 |

## Chess960 producer behavior

Run 48007857821 originally failed at zero-based record 28. Run
48130628491 reproduced the failure, capturing original input, official
export, native members and raw row/body evidence. Rows 28, 34, 84 and
90 have a cleared physical variant bit with an explicit Chess960 tag
and standard-compatible castling geometry. Official exports preserve
Chess960. Row 28 has FEN 3k4/8/8/8/8/8/8/R3K3 w Q - 0 1, equivalent
to the input's Shredder-FEN A castling right.

The fix retains the raw bit and admits the observed explicit Chess960
declaration when the cleared bit is consistent with standard geometry;
nonstandard active geometry with a cleared bit and explicit Standard
with a set bit are rejected. Native replay retains variant identity.
No unverified no-FEN exception admitted. Preserved native fixture:
scripts/scid5/fixtures/geometry-48130628491, with exact checksums.
The subsequent hosted run passed all 112 cases, including the four
original discrepancies.

## Remaining independent work

Selective/full field parity is extended to all raw fields; the
additional tests await hosted verification. The namebase uses bounded
two-pass span admission and typed raw info history/latest access;
benchmark against the previous one-pass implementation before adoption.
Separate diagnostic index/raw-name/span caps are not a final source
resource policy. All 960 starting positions, historical producer
compatibility, independent namebase/lifecycle cases, cancellation,
cross-platform native CI and paired regression gates remain outstanding.
No task requiring final v0.1 integration or release is closed here.

## All-start qualification at e2e9fdd

Run https://github.com/forceply/scidvault/actions/runs/48133086115,
starts960 job: all 960 starting positions passed independent input and
official reopen parity, 21,113 moves, 22,073 comments. Both receipts
have fingerprint f84f160dce0ee30b2c199e98db441fdf485c8ad7de75d72cea6453458c1bb1e5.
The raw variant bit is set for 942 rows and clear for 18; all 960 logical
variants are Chess960. Cleared physical IDs: 414, 430, 446, 454, 460,
461, 502, 508, 509, 518, 524, 525, 532, 533, 548, 549, 692, 693.
This independently expands the verified producer rule. Geometry job
also passed preserved fixture and freshly generated producer parity.
Strict Rust checks and OpenSpec passed:
48133068311 and 48133068440. Further coverage remains pending.

## Independent raw-field oracle

Refreshed discovery admitted micaherne/scid-ts only as an isolated
raw-row comparator. Run 48133845096 failed upstream strict TypeScript
build: IndexEntry does not declare the deleted property used by the
source. Run https://github.com/forceply/scidvault/actions/runs/48134166292
at 15c7a40 passed after a declaration-only module augmentation in the
temporary upstream checkout; no executable decoder source changed.
All 32 scalar fields matched independently for 8,194 arbitrary full
rows (including all-zero and all-one) and 112 producer rows. Total
265,792 field comparisons, including full 47-bit offsets, flags, raw
annotation ratings and home-pawn bytes. This is raw extraction parity,
not acceptance of malformed or semantically invalid records. Exact
receipts and upstream build diagnostics are retained in
qualification/scid5/48134166292/.

## Independent namebase/lifecycle case at e59407b

Run https://github.com/forceply/scidvault/actions/runs/48134704652,
metadata job passed. The pinned official producer wrote DB-info updates
and marked physical record 1 deleted. An independently authored fixture
extension interleaved an unknown info key, a duplicate player entry
referenced by that record, a final known info update and a 1,000-byte
UTF-8 name. Official reopen and native decoding agree on the latest
known info values and deletion flag; all seven raw info entries and
all typed name IDs survive, including the duplicate. All five games,
including the marked-deleted physical record, match the input and
official export; companions unchanged. Receipts:
qualification/scid5/48134704652/. Strict Rust tests, fmt and Clippy
passed at 48134705169 (63 tests, two ignored).
This qualifies physical identity, not yet the public ordinary-query
filter or ChessDB logical catalogue.

The two-pass namebase candidate is still provisional pending the
hosted same-runner independent A/A2/B diagnostic against 2b3f305.

## Rejected namebase candidate

Independent same-runner diagnostic 48135330155 at 39d7e67, compared
with 2b3f305 (two independent baseline builds, five rotated A/A2/B
rounds, 30 samples/arm/round, independently checked full name
fingerprints). Warm namebase parse only, not a public driver benchmark.

| Entries | A median ms | Two-pass B median ms | Paired B/A | Peak RSS A/B KiB |
| ---: | ---: | ---: | ---: | ---: |
| 100,000 | 1.240 | 2.214 | 1.788 | 8068 / 7036 |
| 1,000,000 | 14.680 | 23.432 | 1.598 | 58400 / 50968 |

A2/A paired medians 1.003 and 0.992. Despite reduced peak memory,
the two-pass parser is rejected as a general fast path; slowdown
is repeatable and not explained by control drift. All samples,
environment and result identity retained in qualification/scid5/48135330155/.
The next candidate uses a budget-checked single pass, tracks actual
retained capacity on allocation growth, and retries with the exact
per-kind preflight only when geometric slack would exhaust admission.
The updated benchmark exercises the actual finite production-style
span budget (256 MiB), not only the unlimited diagnostic wrapper.
Do not accept either timing or memory before inspecting the paired rerun.

## Historical producers

Historical run 48135598879: all three pinned release versions passed
the 112 Chess960 geometry cases. SCID 5.1.0 and 5.2.202603 also passed
authored input/reopen parity. SCID 5.0.2 passed all five authored
records against the official reopened export, but input parity failed
at the original WhiteElo tag in record 0. The original MIT
codec_scid5.h at ab013bd078d7a4d1afb1460f5111f366dc5679a4 shifts
the black rating type by three rather than two when writing the packed
word; its own decoder uses the two-bit shift. This overlaps white's
rating field. The stored record and official reader agree with our
decoded raw type values (white 1, black 0). Later producers fix the
packing. A headerless file cannot identify the producer or reconstruct
the original overwritten bits; do not guess or normalize them.
Preserve source facts and the failed input comparison. This is a
producer-origin fidelity limitation, not grounds for waiving other
historical checks. Evidence: qualification/scid5/48135598879/.

## Single-pass candidate still rejected

Run 48135985877 at af6a67f, explicit finite span cap 256 MiB:

| Entries | A median ms | Single-pass B median ms | Paired B/A | A2/A |
| ---: | ---: | ---: | ---: | ---: |
| 100,000 | 1.285 | 1.630 | 1.265 | 0.997 |
| 1,000,000 | 22.719 | 25.024 | 1.106 | 1.046 |

The smaller tier is a reproducible regression and the larger tier
does not establish non-regression. No production acceptance.
Next candidate stores two 32-bit offsets per span when the entire
admitted raw namebase fits u32, retaining a full-width fallback for
larger sources. A short-varint fast path and exact-capacity fallback
preserve strict format and admission semantics. Benchmark and
correctness gates must be repeated on the actual finite cap.

## Compact-span candidate: improved but not accepted

Run 48136609070 at f0c8352, same finite budget and paired protocol:

| Entries | A median ms | Compact B median ms | Paired B/A | A2/A | Peak RSS A/B KiB |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 100,000 | 1.816 | 2.117 | 1.167 | 0.998 | 7916 / 6668 |
| 1,000,000 | 20.155 | 20.942 | 1.038 | 1.001 | 58276 / 46628 |

The compact representation reduces peak RSS by about 16% and 20%,
respectively. Both timing penalties exceed control drift; the candidate
is not accepted as the production fast path. Full receipts retained in
qualification/scid5/48136609070/. Rust correctness/lint, metadata
projection, and the independent raw-field oracle passed at f0c8352
(runs 48136609001, 48136609012 and 48136609284). No public support
claim or performance waiver is made.

## Correctness-first scoped source checkpoint

Owner direction: finish validated full SI5 reading before optimizing its
latency. Keep all known regressions visible, but do not spend the
correctness milestone on parser micro-optimization. Establish executable
independent correctness and benchmark infrastructure now; comparative
optimization follows qualification of the complete read contract.

At c80b81b the independent conformance example was switched from ad hoc
file reads to the reusable internal source5::Source/Session/Record path.
It opens retained read-only companions, owns one bounded native
name directory, borrows row/name data, validates all annotations and moves
before returning a physical record, and checks source stamps before and
after the scope. Read-only raw row/name/body evidence and explicit text
encoding are retained. The diagnostic replays an already validated body
a second time to export it. This is deliberate correctness-first work,
not an accepted high-performance production path.

- 48141651931: strict Rust checks passed (65 tests, 2 ignored).
- 48141688323: all five original independent cases passed using the
  reusable source.
- 48142243001: six independent cases passed; the new held-out case
  independently checks all seven rating systems on both sides, seven
  ECO values including subdivisions, nonrelative event dates, partial
  game dates, null moves, UTF-8 custom tags and compact known tags.
  Seven games, 28 moves, 35 comments and 49 extra tags passed against
  original input and official reopened output.
- 48142883628 at 3aeaf3f: strict Rust checks passed (67 tests, 2 ignored).
  Active source admission cancellation, cancellation/retry, distinct
  invalid-name/index/resource errors and a complete source-backed
  sparse read beyond 4 GiB passed. Cancellation uses bounded I/O chunks
  and checks name-directory parsing. Source-level scope cancellation
  also reaches each record validation.
- 48142883882: bounded ASan coverage-guided parser qualification passed
  200,000 iterations, including SI5 index/name/body branches and
  independent Chess960 seeds. This is bounded robustness evidence, not
  exhaustive safety; final coverage 2195, features 5313, peak fuzzer
  RSS 335 MiB. Existing SI3/4 targets remain present.
- 48142883749: independent raw-field oracle passed again.
- 48142883933: all six producer gates passed on the cancellable source
  checkpoint; retained per-case machine-readable evidence under
  qualification/scid5/48142883933/.

New cross-platform tests at 1b20fb7 consume the original independently
generated geometry companions directly on each native runtime runner,
compare 112 Chess960 starts/336 moves/336 comments/112 NAGs, check
unchanged native bytes, and exercise malformed-record scratch reuse
and source change during the scope. New results still need inspection.

At 1f719ef, the independent comparator became record-streaming, and
the real-corpus workflow 48143215292 was launched at 1k/25k/100k/1M.
It uses the pinned public CC0 Lichess archive, exact unnormalized
prefix and official SI5 producer, independently compares every reopened
game including extended metadata and tags, then executes separate
native source open/header/full-annotated-scan timing diagnostics (five
fresh processes with peak RSS). No giant TSV or native corpus is
uploaded. This is diagnostic baseline collection only, not Q5
comparative acceptance. See the correctness-first plan and benchmark
admission matrix. Larger tiers, full shared-contract dispatch, logical
query/record/CLI conversion, final performance and independent review
remain open. Neither v0.1 branch nor main has been modified.
