<p align="center">
  <img src="https://raw.githubusercontent.com/forceply/scidvault/main/assets/logo.png" width="220" alt="ScidVault logo" />
</p>

<h1 align="center">ScidVault</h1>

<p align="center">
  <strong>Native SCID chess database driver for Rust.</strong><br />
  Read SCID v3/v4/v5 directly · typed search · opening exploration · staged SI4 export.
</p>

<p align="center">
  <a href="https://github.com/forceply/scidvault/actions/runs/49174263127"><img src="https://github.com/forceply/scidvault/actions/workflows/scidvault-020-registry-qualification.yml/badge.svg" alt="0.2.0 qualification"></a>
  <a href="https://crates.io/crates/scidvault"><img src="https://img.shields.io/crates/v/scidvault?style=flat-square&color=blue" alt="crates.io version"></a>
  <a href="https://docs.rs/scidvault"><img src="https://img.shields.io/docsrs/scidvault?style=flat-square" alt="API documentation"></a>
  <a href="https://github.com/forceply/scidvault/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=flat-square" alt="MIT license"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.88%2B-orange?style=flat-square" alt="Rust 1.88 or newer"></a>
</p>

<p align="center">
  <a href="https://forceply.com/libraries/scidvault"><strong>Project website</strong></a> · <a href="https://forceply.com/developers">Developer recipes</a> · <a href="https://forceply.com/benchmarks">Benchmarks</a>
</p>

---

Read existing SCID files directly without converting them to PGN or importing them into another storage engine.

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

The final hosted comparison covers 1K, 25K, 100K, 1M and annotation-heavy SI5 corpora. On the million-game tier, the native header projection is **3.35× faster**, while official SCID leads body traversal. Median time including opening and scan:

| SI5 operation, 1M games | ScidVault | Official SCID |
|---|---:|---:|
| Open + native headers | **465 ms** | 1,560 ms |
| Open + owned mainline | 11.48 s | **4.51 s** |
| Open + fast mainline | 4.52 s | **2.77 s** |
| Open + full tree | 11.87 s | **4.84 s** |
| Full-tree peak RSS | **94.8 MiB** | 552.5 MiB |

The full-tree measurement used about **5.8× less peak process memory** in ScidVault. Median opening alone in this arm was 62 ms versus 1,196 ms. Five samples per arm on the million-game tier; 30 samples on smaller tiers, matching projected output. Fast mainline validation differs. [Final SI5 evidence](https://github.com/forceply/scidvault/actions/runs/49191343159).

### Independent native reader comparisons

**SI4, 25,000 games:** median mainline scan latency, seven samples, identical ordered mainline hashes and counts (full comparator run):

| Implementation | Open | Scan |
|---|---:|---:|
| ScidVault | **3.38 ms** | **75.33 ms** |
| scidtopgn | 11.21 ms | 707.49 ms |
| Brett | 44.95 ms | 2,149.23 ms |
| chess-scid-rw | 5.87 ms | 20,750.35 ms |

ScidVault's scan was approximately 9.4×, 28.5× and 275× faster, respectively, on the measured adapters. Brett loads complete game structures and its open can include accelerator work; equivalent mainline output is not equivalent internal materialization. This is not a comparison of indexed searches.

**SI5, 25,000 games:** median open + mainline projection (30 samples):

| Implementation | Open + scan |
|---|---:|
| Official SCID (C++) | **139.97 ms** |
| ScidVault | 392.51 ms |
| libscid | 453.34 ms |
| QtScid | 680.55 ms |
| JfxChess | 2,638.81 ms |
| chess-scid-rw | 24,915.26 ms |

ScidVault also opens and scans headers in 15.04 ms versus official SCID's 27.37 ms and QtScid's 27.57 ms. Both final comparative workflows passed; all listed arms were admitted after output checks. [Detailed results](docs/performance-0.2.md) · [SI4 comparator evidence](https://github.com/forceply/scidvault/actions/runs/49191346140).

Earlier independent SCID and other implementation comparisons are documented in the [benchmark history](https://github.com/forceply/scidvault/blob/1a9c56a0a83e55e1c4927086676c5d547eaebb41/docs/benchmarks/README.md). Comparisons with different materialization or validation scopes are diagnostics, not a competitive ranking.

## Architecture

ScidVault is a native storage driver, not a new database format.

| Layer | Responsibility |
|---|---|
| ScidVault | Native SCID file access, decoding, metadata, search, opening exploration and staged SI4 output |
| [ChessDB](https://github.com/forceply/chessdb) | Common typed query, record, capability, cancellation and pagination contracts |
| ChessDB Exec | Reusable execution primitives without requiring a shared storage engine |
| [GigaChess](https://github.com/forceply/gigachess-rs) | Chess rules, Board96 positions and compact 16-bit moves2 |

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

ScidVault is the native SCID driver, not a new storage format.

- [ChessDB](https://github.com/forceply/chessdb) — Shared typed query, record and capability contracts.
- [GigaChess Rust](https://github.com/forceply/gigachess-rs) — Native chess rules, Board96 and moves2.
- [CBVault](https://github.com/itshak/cbvault) — Read ChessBase databases, opening books and archives directly.
- [PgnVault](https://github.com/forceply/pgnvault) — Parse, validate, stream and edit PGN; optional native ChessDB driver.

ScidVault 0.2.0 uses ChessDB 0.4.0 and GigaChess 0.5.1. Choose only the libraries you need. Each is independently distributed; check the compatibility matrix before combining different published Rust versions.

[Explore ForcePly](https://forceply.com/libraries) · [Architecture and compatibility](https://forceply.com/developers#compatibility)
