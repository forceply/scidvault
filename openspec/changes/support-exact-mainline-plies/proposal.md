## Why

The SCID index reports plies modulo 1024; that fact cannot represent precise game length or nonempty opening selection. Consumers need typed ChessDB `MainlinePlies` predicates without materializing every record or substituting the index fact.

## What Changes

- Add checked, body-backed `NumberField::MainlinePlies` query and metadata opening selection in SI3/SI4/SI5, including zero and counts exceeding 1023.
- Preserve `ReportedCount(Plies)` modulo semantics, indexed-only header projection, existing header-only lanes, source immutability and prepared-opening snapshot scope.
- Evaluate lazily, share one body fetch, and fuse a count-required opening traversal with the first matched position/continuation.
- Qualify capability, parity, error ordering, cancellation, stale-source handling and matched performance.

## Impact

- Affected specs: scid-exact-mainline-plies
- Affected code: `src/search.rs`, `src/opening.rs`, SI3/4 and SI5 driver implementations; no schema, dependency or file-format changes.
