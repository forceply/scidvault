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
