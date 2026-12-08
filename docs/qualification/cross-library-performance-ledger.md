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
| [ChessDB](https://github.com/itshak/chessdb/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | b3a49b3fc266440005b666672a8aaca38af5b14f | 42d3ff7 |
| [CBVault](https://github.com/itshak/cbvault/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 7fcdf641a141c0d333fdca25c1cd2b2a6f042db7 | fa7e011 |
| [PlyByte](https://github.com/forceply/plybyte/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | b0e3f8eb240f672aa9b3c78596253275b0fe9124 | de40562 (review consolidation; main is initial commit) |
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
