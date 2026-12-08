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

## Independently qualified real-game tiers and native runtime

Run 48143215292 at 1f719ef passed all four real-corpus jobs. Native
SI5 companions were produced independently from exact unnormalized
CC0 archive prefixes; every record was checked against the official
reopened output, including tags and typed metadata. Before/after
companion fingerprints matched. Exact receipts, five samples,
environment, prefix manifest and native file checksums are retained
in qualification/scid5/48143215292/.

| Games | Moves | Comments | Open median ms | Header scan median ms | Validated traversal median ms | Peak RSS KiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1000 | 65615 | 10699 | 0.101 | 0.020 | 9.600 | 3468 |
| 25000 | 1648722 | 296860 | 2.762 | 0.534 | 357.063 | 5600 |
| 100000 | 6697455 | 1078123 | 10.264 | 2.163 | 1393.055 | 12676 |
| 1000000 | 66636922 | 11676264 | 67.484 | 16.359 | 11432.778 | 95976 |

At 1M, 3,003,555 NAGs and 7,014,111 extra tags also matched. The
timing is an initial diagnostic (fresh processes, uncontrolled OS
cache, different runner per tier, double validation/traversal), not a
paired competitor result. Do not infer scaling ratios across runners.
Runtime 48143817803 at 1b20fb7 passed all six native platforms after
rerunning the cancelled macOS ARM job. Original geometry fixture
interchange and source preservation were executed; this does not
yet establish six-platform final shared-contract qualification.

## Reusable owned reader and additional gates

b5543c1 introduces statically specialized native row/name access and
one shared metadata/owned record projector, retaining legacy paths.
The SI5 source now retains its borrowed native row and preserves all
56 bytes of provenance. The common ChessDB dev pin is unchanged;
this is internal qualification, not a final public driver or new
compatibility API. The initial 112 owned geometry and typed fields
tests passed 48158801607, and strict checks after the local-receipt
literal correction passed 48160052255 (71 tests, two ignored).
The existing proposed metadata projection gate also passed.

114cd9f adds independent owned trees/typed header values against
original input and official reopen, with raw facts that the portable
record cannot express kept explicitly as physical evidence. Present
typed ratings are compared; the provisional ChessDB owned contract's
missing non-Elo domain representation still requires final integration
qualification. Empty variations/initial NAG semantics remain subject
to the common contract. No unsupported data silently discarded.
The separate real-corpus workflow 48159940317 now requires complete
owned-tree comparison before native timing diagnostics.

278dd62 adds 5M/10M native capacity workflow 48159444428. It imports
bounded 500k-game batches from independently pinned consecutive
archives, preserves distinct Site URLs, uses explicit larger resource
caps, streams official reopened PGN and native output through pipes,
and runs exact per-record comparison before timing. New batch smoke
and custom-start Chess960 EP/promotion/null cases are in 48160288217.
These gates are not marked passed until inspected. Two superseded
queued fixture matrices 48159444142 and 48159940351 were cancelled
in favor of the expanded latest matrix, not because of codec errors.

3210e27 extends the private local-only receipt harness to SI5.
Its first compilation failed due to a JSON format literal typo
(48159773314, 48159773220), corrected at 802f370. Rerun 48160052189
passed synthetic fixture counts, repeat comparison, source immutability,
owner-only receipt permissions and refusal to produce a receipt for
a malformed namebase. Only sanitized status/revision uploaded;
qualification/scid5/48160052189/. No private corpus has been accessed.

The first milestone is not yet accepted. Final unified generation
dispatch, public ChessDB read/query/conversion and release pins,
owned absent-rating semantics, final independent review, and the
remaining runtime and capacity gates still need completion.
No namebase tuning or competitive performance claims advanced ahead
of the full-read correctness milestone.

## Extended owned and historical qualification

48160288217 (4251632) passed 8/8, including authored, geometry,
starts960, rich, metadata, heldout, batch and edge960. Independent
owned input/reopen comparison verified 241,427 moves, 177,221 comments
and 184,200 NAGs in the rich 1,000-record fixture; the edge960 corpus
verified 29 moves, 34 comments and 16 NAGs across five custom-start
records. The all-960 fixture verified 21,113 moves and 22,073 comments.
Compact receipts are retained in qualification/scid5/48160288217/.
48159444038 passed all six native runtime targets at 278dd62.
48160737351 passed OpenSpec validation.

Historical producer qualification 48163630429 at d3f5462 passed all
six jobs with separate reader and producer-loss classifications.
The original authored SCID 5.0.2 input comparison intentionally fails
on record zero: WhiteElo 2400 / BlackUSCF 2300 is stored as WhiteRating
2400 / BlackElo 2300, raw tuple [2400,2300,1,0]. The original failing
log, exact original input, reopened PGN, native companions, raw rows,
and both separately classified physical/owned receipts are retained
in qualification/scid5/48163630429/5.0.2-authored/. Only the exact
known fixture SHA, producer revision and rating tuple admit this
classification; every other checked field must still match. No
automatic rating repair and no general expected-failure waiver.
The strict original-input result is not lossless. All historical
producer reopened comparisons pass, and other authored/geometry
input comparisons pass.

## Benchmark review

48158801632 (b5543c1) confirms bounded-namebase parse median paired
regression of 14.70% at 100k and 2.04% at 1M; peak process RSS falls
from 8060 to 6832 KiB and 58420 to 46812 KiB, respectively. The A/A2
paired median ratios are 0.9944 and 0.9960. Keep the regression open.
The full samples, revisions and environment are retained in
qualification/scid5/48158801632/.

48158801645 (b5543c1) passed the existing SI4 comparison including
Brett. At 25k games native mainline projection medians are ScidVault
91.397 ms, scidtopgn 707.504 ms, Brett 2161.681 ms and chess-scid-rw
20787.378 ms. These are specifically mainline parity diagnostics
with differing representations and validation levels, not SI5
comparisons or comprehensive release regression acceptance. Exact
receipts retained in qualification/scid5/48158801645/.

b01926b establishes separate raw-index comparative diagnostics with
unchanged pinned scid-ts executable code. The existing independent
32-field comparison must pass before timing. Both tools now consume
the same input and all 32 physical values (including the complete
47-bit offset), produce the same dual 32-bit arithmetic digest, and
report load, scan and peak RSS. The 112-row native geometry fixture
and deterministic arbitrary 100k/1M row datasets are distinguished;
the latter are not valid game corpora. Five randomized rounds with
six samples per arm and fresh processes, A/A2 control (same Rust
binary), no claim of independently compiled baseline or full logical
parity. Run 48163899060 has been submitted; results are pending.

### First equivalent SI5 raw-field comparative result

48163899060 at b01926b passed the exact 32-field oracle and every
timed digest. Each of the three inputs has 30 independent fresh-process
samples per arm, five randomized rounds, same hosted runner, warm
filesystem and same-binary A/A2 control. All digests matched.

| Rows | ScidVault scan median ms | scid-ts scan median ms | Paired ratio | ScidVault peak RSS KiB | scid-ts peak RSS KiB |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 112 | 0.007518 | 2.474423 | 329.25 | 2176 | 50568 |
| 100000 | 6.706317 | 177.560898 | 26.40 | 7548 | 143676 |
| 1000000 | 66.828144 | 1524.819307 | 23.02 | 56828 | 625822 |

The million-row load medians are 19.356 and 19.573 ms respectively.
The benchmark includes the arithmetic digest inside the scan time;
scid-ts materializes IndexEntry objects, while the borrowed Rust
reader extracts scalar fields on demand. The 112 rows are original
native geometry; larger tiers are intentionally arbitrary raw rows.
The comparison does not qualify actual large-database namebase,
record or query workloads, full annotation reading or equivalent
malformed input handling. Fresh-process runtime warmup is reflected
in scan timings; process launch is outside scan, RSS includes the
runtime. No universal reader speed claim. All samples and exact
independent oracle receipts are retained in qualification/scid5/48163899060/.
