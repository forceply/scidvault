# ScidVault 0.3.1 user guide

ScidVault is a native Rust driver implementing the ChessDB 0.5 read contract and explicit fresh SI4 export.
The release targets Rust 1.88 or newer, ChessDB 0.5.0, and GigaChess 0.6.1.

```toml
[dependencies]
scidvault = "0.3.1"
chessdb = "=0.5.0"
gigachess = "=0.6.1"
```

## Open and search

Supply the index path, not a PGN or companion file. Keep all three native files
together under the same base name. The default encoding is UTF-8. Choose a
supported legacy encoding explicitly when the source requires it.

```rust
use chessdb::{
    query::{Expr, Query},
    read::{Database as _, SearchCount},
    record::Cancel,
};
use scidvault::{Database, Options};
use std::path::Path;

fn count(path: &Path) -> Result<u64, chessdb::record::Error> {
    let cancel = Cancel::default();
    let db = Database::open(path, Options::default(), &cancel)?;
    db.read(&cancel, |session| session.query_count(&Query::new(Expr::True)))
}
```

Inspect `Session::profiles` (ChessDB's Session trait) and query capabilities
before constructing queries. Do not infer universal support from a profile
name alone. Use the typed errors and coverage information rather than treating
unavailable metadata or undecodable records as absent matches. When streaming
records via `RecordStream::stream_records`, pass `Eligibility::Games` (SCID
does not distinguish separate analysis-only records and fails closed on
`Eligibility::GamesAndAnalysis`).

## Format and operation inventory

| Operation | SI3 | SI4 | SI5 |
| --- | --- | --- | --- |
| Open existing database, read-only | Yes | Yes | Yes |
| Record browse, header, owned read and stream | Yes | Yes | Yes |
| Native search, count, pages and opening explorer | Capability-dependent | Capability-dependent | Capability-dependent |
| Prepared opening explorer | Yes | Yes | Yes |
| Staged creation from canonical records | No | Yes, separate export API | No |
| In-place update, delete, compaction | No | No | No |

The public driver implements the ChessDB session, record browse/read/stream,
header read, identity inspection, lifecycle read, query pages and witnesses,
search count, ordinary opening count/statistics/rows and prepared explorer
traits. Lifecycle read is not lifecycle mutation. Exact predicate support and
metadata origins must be checked via the capability interfaces. Read coverage
and record attributes distinguish native reported fields from exact owned
values. Deleted records and unsupported selections follow the shared contract.

## Prepared opening explorer

Use `PreparedOpeningExplorer::prepare_opening` with the same query membership
expression and target position you intend to reuse. The handle owns its rows,
is resource-limited via `OpeningPreparationLimits`, and can outlive an
individual read scope on the same open database. Use
`prepared_opening_count`, `prepared_opening_statistics`, and
`prepared_opening_rows` for count, continuations and ranked pages. Reuse across
allowed sorts without re-preparation. Membership expression, target and
snapshot mismatches return the contract's typed errors. Never transfer a
prepared handle or cursor to another open database or retain it across source
changes. Propagate cancellation. Preparation is explicit, not an automatic
cache; callers own retained-memory budgets and may prefer ordinary operations.

## Reader and writer limitations

The driver is read-only and does not provide transactional isolation from
external changes to companion files. Prevent concurrent writers, retain the
same open handle for a read sequence, and reopen after external modification.
Use `Options` and the `LegacyLimits` and `Si5Limits` for source size budgets.
Malformed, unsupported or out-of-budget sources return typed errors.

`si4_export::create` stages a fresh SI4 family in a destination directory
that must not already exist. Supply canonical `PlayableRecord` values;
do not convert through PGN. `create_with_policy` optionally approves only
source-evidence and reported-count metadata losses and reports each category.
The default policy is strict; other unsupported facts remain errors.
Inspect the report, preserve the original database, and do not treat export
as an in-place rewrite, full fidelity to every possible source format, or
a general transactional write API.

## Migration from 0.3.0 to 0.3.1

Pin `scidvault = "0.3.1"`, `chessdb = "=0.5.0"` and `gigachess = "=0.6.1"` in a single nominal dependency graph. This adds exact body-backed mainline ply filters and adopts the owning standard-FEN correctness patch. No physical format migration is needed.

## Historical migration from 0.2.0 to 0.3.0

1. Update dependencies together to `scidvault = "0.3.0"`, `chessdb = "=0.5.0"`,
   and `gigachess = "=0.6.0"` so your dependency graph keeps a single nominal
   `Board96` and `ChessDB` type identity (`cargo tree -d --locked`).
2. Update any `chessdb::read::VisitError` match arms if you did not already
   handle `VisitError::Request(_)`, and pass `Eligibility::Games` for SCID
   record streams.
3. No native SCID storage migration or on-disk format change is required.

See the repository's public qualification workflows and
[0.3.0 performance report](performance-0.3.md) (alongside historical
[0.2.0 evidence](performance-0.2.md)) for exact scope, comparative diagnostics,
and residual limitations.

### Exact mainline length

ScidVault 0.3.1 enables `MetadataAtom::Number` with `NumberField::MainlinePlies`
for SI3/SI4/SI5 queries and metadata opening selection. A lower bound
of `Some(1)` selects nonempty mainlines. It is a checked body-derived query
fact rather than an indexed header field, so broad unprepared searches must
read candidate bodies. The original `ReportedCount(Plies)` remains modulo
1024 and `HeaderReader` does not advertise exact ply count as an indexed
projection. Exact count and first opening occurrence share one checked scan
when a count-dependent opening selection reaches that leaf.

```rust
use chessdb::{metadata::NumberField, query::{Expr, MetadataAtom, Query, RecordAtom}};

let nonempty = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Number {
    field: NumberField::MainlinePlies,
    min: Some(1),
    max: None,
})));
```

Apply this expression to ordinary query pages/counts or opening selection.
A previously unsupported native capability is now provided, but this is not
a constant-time indexed filter. A checked body scan may be needed for each
candidate; mixed position and annotation predicates may require additional
existing traversal lanes.
