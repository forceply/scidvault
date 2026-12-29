## Design

Use the existing full checked native scanner, count the last depth-zero relative ply (not FEN move numbering or variation moves). Header-only queries and header projection continue to use the physical row. The query capability and header origin are distinct: `MainlinePlies` is not an indexed or currently available header projection. `ReportedCount` remains modulo 1024. Exact semantics never infer counts from the existing pawn/material reachability certificate.

The exact view memoizes the fallible result of the count leaf only within one record evaluation and reuses the existing body bytes when replay/annotation is also required. Keep native cancellation, resource and unsupported errors; restore a fallible count error only when the authoritative evaluator reached that leaf and failed. Preserve Boolean short-circuit and existing replay error ordering. Count scanning validates the full native move stream and structural suffix, not semantic interpretation of unrelated text encoding. No persistent or global count cache. Source stamps retain their preexisting limits; never claim transactional isolation from arbitrary external writers.

Opening selection that reaches the count leaf performs one fully checked scan for exact length and first matching position plus continuation; no second traversal. If selection never reaches the leaf, existing ordinary/certified path remains. Mixed position/annotation queries may perform a distinct checked pass because existing ChessDB replay/annotation evaluation has separate traversal contracts; do not claim universal one-pass operation.

## Qualification

Validate synthetic SI3/SI4/SI5 0/1/1024+, wrong modulo header, variations, annotations, malformed body, cancellation, stale source and prepared cursor; cross-check exact count with owned logical records and opening rows/count/statistics/prepared parity. Compare current release and candidate on unchanged header/query/opening lanes using paired, same-input release builds; compare new exact lanes against exact owned-record count or unrestricted opening where all rows have moves. Report corpus limits and no universal performance claim.
