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
| [ChessDB](https://github.com/itshak/chessdb/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | f815411bb686688f012b6f82f03aa646173c2965 | 42d3ff7 |
| [CBVault](https://github.com/itshak/cbvault/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 9e17636711a4a22a884e17700bd24b92b711b8bf | fa7e011 |
| [PlyByte](https://github.com/forceply/plybyte/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 3b11dc3c825cd7ffd1334522d846b0fa434a85a5 | de40562 (review consolidation; main is initial commit) |
| [GigaChess Rust](https://github.com/itshak/gigachess-rs/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 84128a60558598eaa4000167e845f5ab9aa0ce48 | ece6670 |
| [PlyBridge](https://github.com/itshak/plybridge/tree/openspec/share-native-performance-findings/openspec/changes/share-native-performance-findings) | 40a768f9b729840994dedd7b65090a7a35833041 | 5c0a724 |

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
  passed; real corpus performance pending. No speed claim.
- F08 benchmark corpus representability: SCID4 has a 524287 unique-site
  ceiling; first million Lichess import failed (48014138446, error
  code omitted by old oracle harness). Likely unique game URL ceiling,
  not confirmed cause until projection receipt. New explicit benchmark
  Site projection with retained source prefix hash, counts, changed
  row count; no silent production normalization. Reuse the projected
  input across formats if comparing; no comparison against unmodified
  or separately annotated corpus claimed.

## Update discipline
Record F07/F08 in relevant sibling proposals as hypotheses/workload
requirements, retain new measured evidence; do not alter reviewed
implementation branches. OpenSpec validation and review before adoption.
