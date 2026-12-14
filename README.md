<p align="center">
  <img src="./assets/logo.png" width="220" alt="ScidVault logo — archival chess folders and a metallic vault" />
</p>

# ScidVault

**Native SCID chess database driver for Rust.**

Read classic SCID v3/v4 and modern SCID v5 databases directly, without converting them to PGN or importing them into a different storage engine. Search games, browse records, explore openings, and transfer structured game data using a common Rust database API.

[![crates.io](https://img.shields.io/crates/v/scidvault)](https://crates.io/crates/scidvault) [![docs.rs](https://docs.rs/scidvault/badge.svg)](https://docs.rs/scidvault) [![MIT license](https://img.shields.io/badge/license-MIT-blue)](LICENSE) [![Rust 1.88+](https://img.shields.io/badge/Rust-1.88%2B-orange)](https://www.rust-lang.org/) [![Qualification](https://github.com/forceply/scidvault/actions/workflows/scidvault-020-registry-qualification.yml/badge.svg)](https://github.com/forceply/scidvault/actions/runs/49174263127)

## Why ScidVault?

- **Native access:** read existing SCID v3, v4 and v5 file families in place. No SCID executable or intermediate PGN is required.
- **Interactive search:** typed queries, counts, ordered pages, witnesses, opening statistics and reusable prepared opening exploration. Discover exact predicate support through capabilities.
- **Portable game records:** moves, variations, supported comments, NAGs and metadata through ChessDB logical records with explicit coverage and error handling.
- **Direct export:** create a fresh SI4 database from canonical playable records, with strict default loss policy and explicit loss reporting.
- **Designed for large collections:** bounded source reads and reusable scratch; optional resource-limited preparation for repeated queries.
- **Pure Rust, MIT:** a native driver with a single GigaChess chess-rules foundation and no unsafe code in ScidVault.

## Version 0.2.0

The first coordinated package release is **0.2.0**, using [ChessDB 0.4.0](https://crates.io/crates/chessdb), [ChessDB Exec 0.4.0](https://crates.io/crates/chessdb-exec) and [GigaChess 0.5.1](https://crates.io/crates/gigachess). The implemented driver has passed the [19-job exact-source registry qualification](https://github.com/forceply/scidvault/actions/runs/49174263127), including six operating system/architecture combinations and Rust 1.88. [Version 0.2.0 is published on crates.io](https://crates.io/crates/scidvault/0.2.0). See the [release notes](https://github.com/forceply/scidvault/releases/tag/v0.2.0).

## Supported formats and operations

| Operation | SCID v3 | SCID v4 | SCID v5 |
|---|---|---|---|
| Native family | .si3 / .sn3 / .sg3 | .si4 / .sn4 / .sg4 | .si5 / .sn5 / .sg5 |
| Read existing databases | Yes | Yes | Yes |
| Browse, headers, logical read and stream | Yes | Yes | Yes |
| Native queries, count, pages, witnesses | Capability-dependent | Capability-dependent | Capability-dependent |
| Ordinary and prepared opening exploration | Yes | Yes | Yes |
| Create new native database | No | Yes, staged export | No |
| Modify existing database or compact | No | No | No |

Keep all companion files together. Access is read-only; creating a new SI4 family is a separate operation. Full arbitrary-format round-trip fidelity is not promised. Use the [user guide](docs/user-guide.md) for capability and encoding details.

## Get started

Requires Rust 1.88+. Install from crates.io:

```toml
[dependencies]
scidvault = "0.2.0"
chessdb = "=0.4.0"
```



Open and count games directly:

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

Pass the index path, for example `games.si5`, not a companion file. For new SI4 output use `scidvault::si4_export::create` or `create_with_policy` with a canonical playable-record stream and a destination directory that does not exist.

## Performance

### Nearly 6× faster interactive opening exploration

One million independently generated SCID v5 records, exact release implementation, opened database. Ordinary query sequences are compared with prepared sequences including initial preparation; already-prepared interaction is measured separately.

| Workload | Ordinary sequence | Prepared sequence | Speedup | Already prepared |
|---|---:|---:|---:|---:|
| Dense root | 21.19 s | 3.57 s | **5.93×** | 51.03 ms |
| Sicilian (e4 c5) | 22.10 s | 3.69 s | **5.98×** | 22.91 ms |
| Selective player | 2.46 s | 424 ms | **5.81×** | 16.27 ms |

Prepared rows retain about 16 MiB for the dense scenario and 2 MiB for each selective scenario. Preparation is explicit, snapshot-bound and resource-limited, not a universal speedup for one-off queries.

The same million-game qualification verified normalized physical and owned reads against the independent oracle: **66,636,922 moves, 11,676,264 comments and 3,003,555 NAGs**. Missing-name normalization is accounted for. Explorer totals, statistics and sampled pages were checked; this is not an exhaustive million-ID comparison of all predicates.

[Final hosted evidence](https://github.com/forceply/scidvault/actions/runs/49174263127) · [Performance and limitations](docs/performance-0.2.md)

### Native comparison with official SCID (C++)

On the completed rich SI5 corpus (1,000 annotation-heavy games), the final production implementation and official SCID produced matching output digests. Thirty measured samples, warm filesystem, median times including open and scan:

| Operation | ScidVault | Official SCID |
|---|---:|---:|
| Open + native header scan | **0.417 ms** | 0.586 ms |
| Open + owned mainline | 40.45 ms | **19.81 ms** |
| Open + full tree projection | 56.69 ms | **29.00 ms** |
| Open + fast mainline projection | 15.47 ms | **1.69 ms** |

ScidVault's peak process RSS was approximately 2.2–4.3 MiB, compared with 5.1–12.2 MiB for official SCID. The optimized mainline paths have different validation scopes.  [Comparative SI5 workflow](https://github.com/forceply/scidvault/actions/runs/49191343159) · [Legacy comparative workflow](https://github.com/forceply/scidvault/actions/runs/49191346140).

### Independent native reader comparisons

**SI4, 25,000 games:** median mainline scan latency (seven samples), with identical ordered mainline digests:

| Implementation | Open | Scan |
|---|---:|---:|
| ScidVault | 3.27 ms | **75.45 ms** |
| scidtopgn | 11.40 ms | 708.80 ms |
| chess-scid-rw | 5.92 ms | 20,768.81 ms |

ScidVault's scan was 9.4× and 275× faster than the respective measured adapters. Their internal materialization and validation scopes differ; this is not full logical-record equivalence.

**SI5, 1,000 ordinary games:** median open + mainline projection latency (30 samples, matching output digests):

| Implementation | Open + scan |
|---|---:|
| Official SCID (C++) | 5.80 ms |
| ScidVault | 16.12 ms |
| libscid (C API) | 19.49 ms |
| QtScid (C++) | 27.44 ms |
| JfxChess (Java) | 399.31 ms |
| chess-scid-rw (Rust) | 985.41 ms |

ScidVault also opened and scanned native headers in 0.665 ms versus official SCID's 1.308 ms and QtScid's 1.425 ms. See [detailed performance results](docs/performance-0.2.md) for operation boundaries and the remaining optional diagnostics.

Earlier independent SCID and other implementation comparisons are documented in the [benchmark history](https://github.com/forceply/scidvault/blob/1a9c56a0a83e55e1c4927086676c5d547eaebb41/docs/benchmarks/README.md). Comparisons with different materialization or validation scopes are diagnostics, not a competitive ranking.

## Architecture

ScidVault is a native storage driver, not a new database format.

| Layer | Responsibility |
|---|---|
| ScidVault | Native SCID file access, decoding, metadata, search, opening exploration and staged SI4 output |
| [ChessDB](https://github.com/forceply/chessdb) | Common typed query, record, capability, cancellation and pagination contracts |
| ChessDB Exec | Reusable execution primitives without requiring a shared storage engine |
| [GigaChess](https://github.com/itshak/gigachess-rs) | Chess rules, Board96 positions and compact 16-bit moves2 |

Applications can use the same logical contracts across native drivers while each driver retains its own storage-specific execution. Prepared opening handles own their rows, can survive consecutive read scopes on the same database handle, and reject mismatched snapshots.

## Verification and boundaries

The 0.2 implementation is qualified through native reader/writer conformance, historical SCID3 tests, malformed-input and fuzz checks, storage-exhaustion recovery, platform consumers and paired native queries. External mutation is not transactionally isolated: prevent concurrent writers and reopen after source changes. SI5 writing, existing-database mutation and compaction are not supported. Use the explicit limits, typed errors and coverage reports.

- [User guide and API examples](docs/user-guide.md)
- [Performance evidence](docs/performance-0.2.md)
- [Changelog](CHANGELOG.md)
- [Provenance](docs/provenance.md) and [third-party notices](THIRD_PARTY_NOTICES.md)

## Acknowledgments and license

We gratefully acknowledge [Brett](https://github.com/Lakis01/Brett), by Markus Hinterreiter and contributors, for its independent MIT-licensed SCID implementation. ScidVault adapts selected permissively licensed native format code with original authorship and notices retained. See the provenance ledger and third-party notices. External SCID implementations serve as independent executable comparators; no endorsement is implied.

ScidVault is independent of Brett, SCID, SCID vs. PC and BlindBase. [MIT license](LICENSE).

## ForcePly ecosystem

ScidVault is part of [ForcePly](https://github.com/forceply), alongside [ChessDB](https://github.com/forceply/chessdb), [CBVault](https://github.com/itshak/cbvault), [PlyByte](https://github.com/forceply/plybyte), [GigaChess](https://github.com/itshak/gigachess-rs) and the [PlyBridge](https://github.com/itshak/plybridge) conversion application. Each package is independently distributed and has its own release status.
