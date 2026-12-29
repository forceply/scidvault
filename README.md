<p align="center">
  <img src="https://raw.githubusercontent.com/forceply/scidvault/main/assets/logo.png" width="220" alt="ScidVault logo" />
</p>

<h1 align="center">ScidVault</h1>

<p align="center">
  <strong>Native SCID chess database driver for Rust.</strong><br />
  Read SCID v3/v4/v5 directly · typed search · opening exploration · staged SI4 export.
</p>

<p align="center">
  <a href="https://github.com/forceply/scidvault/actions/runs/52544481642"><img src="https://github.com/forceply/scidvault/actions/workflows/scidvault-020-registry-qualification.yml/badge.svg" alt="0.3.1 qualification"></a>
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

- **Native in-place reads:** Open existing SCID v3 (`.si3`), v4 (`.si4`), and v5 (`.si5`) file families directly with no SCID executable or intermediate PGN.
- **Typed interactive search:** Metadata, position, material, and annotation queries, exact counts, ordered pages, witnesses, opening statistics, and explicit snapshot-bound prepared opening exploration.
- **Full checked legality:** Every decoded move is validated fail-closed against [GigaChess](https://github.com/forceply/gigachess-rs) rules (`Board96`, standard chess, and Chess960), preserving moves, nested variations, comments, NAGs, and metadata coverage.
- **Direct staged SI4 export:** Create fresh SI4 databases from canonical playable records via `si4_export`, with strict default loss policy and explicit per-category loss receipts.
- **Bounded memory at multi-million scale:** Verified exact canonical stream parity against official SCID up to **10,000,000 SI5 games** (`902 MiB` peak RSS across `666.6M` moves).
- **Pure Rust, MIT:** Zero `unsafe` code in ScidVault, single nominal `Board96` / `ChessDB` type identity, and Rust `1.88` MSRV.

## Published 0.3.1 vs official SCID: real workloads

**ScidVault 0.3.1 — MIT · official SCID 5.2 — GPL.** Linux x64, one million real SI5 games (66,636,922 mainline plies, 11,676,264 comments and 3,003,555 NAGs). Complete strict normalized game semantics matched; formatting differed.

| Equivalent operation | ScidVault | Official SCID | Speedup |
|---|---:|---:|---:|
| 1M full PGN export, open and flush | **18.061 s** | 25.755 s | **1.43×** |
| Peak process RSS, full export | **96.61 MiB** | 556.49 MiB | **82.6% lower** |
| 1M database, open and export 100 selected games | **109.14 ms** | 1,510.14 ms | **13.84×** |
| Already-open 100-game write and flush | **2.39 ms** | 3.14 ms | **1.31×** |
| Repeated target-prepared 1M opening, root | **19.943 ms** | 27.832 ms | **1.40×** |
| Repeated target-prepared 1M opening, e4 | **13.992 ms** | 27.067 ms | **1.93×** |
| Repeated target-prepared 1M opening, Sicilian | **9.330 ms** | 18.591 ms | **1.99×** |

The selected end-to-end result is driven mainly by database open (97.2 vs 1,324.2 ms). The full export internal write+flush is 17.95 vs 24.13 s (1.34×). Two rotated paired full-export processes give descriptive medians, not statistical significance; OS page-cache state was not controlled.

**Trade-offs:** target preparation follows 2.788 s generation certification; first target-prepared response is 257.5–310.3 ms versus official 25.3–49.8 ms. Even after certification, fresh root/e4/Sicilian position queries take 12.30/222.78/211.38 ms, versus official 2.370/22.963/6.934 ms. Official SCID wins these fresh queries. All ordered IDs and continuation histograms matched. No global fastest claim.

At 100K SI4, full export took 1.728 s versus official 2.426 s and scidtopgn 0.2.0's 5.328 s; complete semantics matched across all three. The separate Brett 25K structured mainline-decode result is 17.68×, not an equivalent full annotation, roster or PGN export comparison.

[Full independent receipt, exact versions, raw data, preparation and limitations](https://github.com/forceply/scidvault/blob/a952d0c921ae51192fc266783a184903666e3121/docs/research/scid031-competitive/README.md) · [Benchmark site](https://forceply.com/benchmarks/scidvault)


## Version 0.3.1

[Published on crates.io](https://crates.io/crates/scidvault/0.3.1) · [Release notes](https://github.com/forceply/scidvault/releases/tag/v0.3.1)

ScidVault 0.3.1 uses the published GigaChess 0.6.1 correctness patch, with the same ChessDB 0.5.0 / ChessDB Exec 0.5.0 nominal types. A checked SI3/SI4 round-trip now covers the formerly misclassified standard FEN with opponent-only castling rights.

Exact decoded game-length filtering is now available through ChessDB `NumberField::MainlinePlies` across SI3, SI4, and SI5. It supports exact ranges, zero-move exclusion, native counts, ordered pages, and opening rows/statistics/prepared exploration. Unlike SCID's modulo-1024 reported header count, this is a checked body fact; ranges above 1023 do not alias short games. Opening filters that reach the count leaf compute its length and first occurrence/continuation together in one full checked scan. Existing indexed-only operations remain unchanged.

On the pre-foundation-upgrade exact-count candidate and pinned public 25,000-game SI5 workload, exact nonempty count matched **24,875 games** in **50.12 ms** (median, 30 samples); materializing complete owned records and collecting matching IDs took **145.35 ms**. Exact nonempty opening count was **60.94 ms**, while the ordinary unrestricted opening count remained essentially unchanged from 0.3.0 (56.48→56.44 ms). This is an added capability, not a speedup claim over a previously supported exact native query. Final released 0.6.1 tests independently verified 25K (x64+ARM64), 100K and 1M public SI5 games, including **996,160 exact nonempty-game IDs and opening rows** at 1M. Paired exact-count change vs. the previous exact-predicate candidate was −1.54% at 1M, with all five median workflows within 1.8%. All six native platforms, MSRV and actual archive consumers passed. Broad exact-count filters must read candidate bodies; no persistent count index is introduced. See the [qualification evidence](docs/performance-0.3.1.md), including the historical 0.6.0 comparison and the 0.6.1 foundation requalification.

## Version 0.3.0

[Published on crates.io](https://crates.io/crates/scidvault/0.3.0) · [Release notes](https://github.com/forceply/scidvault/releases/tag/v0.3.0)

ScidVault **0.3.0** converges onto the current published ForcePly foundation — [ChessDB 0.5.0](https://crates.io/crates/chessdb), [ChessDB Exec 0.5.0](https://crates.io/crates/chessdb-exec), and [GigaChess 0.6.0](https://crates.io/crates/gigachess) (`replay-foundation`) — and delivers verified native traversal, query, and export speedups across all tiers while keeping Rust 1.88 MSRV and full checked legality:

- **15–22% faster unprepared position & opening queries** at 25K SI5 (30 paired blocks vs. `0.2.0`; 10/10 workloads improved at 25K; 9–15% faster on position/opening workloads on annotation-heavy Rich 1K).
- **8.5–18.5% faster checked SI5 body traversal** across 25K, 100K, and 1M games (measured directly at 1M: −8.8% owned mainline, −14.7% fast mainline, −8.5% full tree vs. `0.2.0`) and **11–18.5% faster SI4 export** (`392 ms` vs. `481 ms` on 25K).
- **5.7×–5.9× faster interactive 1M opening exploration** when using explicit `PreparedOpeningExplorer` (`2.93 s` prepared sequence including preparation vs. `16.81 s` ordinary sequence on 1M dense root).
- **10M SI5 exhaustive parity:** Verified byte-exact canonical stream parity against official SCID across 5M (`333.5M` moves, `453 MiB` RSS) and 10M (`666.6M` moves, `902 MiB` RSS) games.

See [0.3.0 performance and qualification](docs/performance-0.3.md), [CHANGELOG.md](CHANGELOG.md), and the preserved [0.2.0 performance ledger](docs/performance-0.2.md).

## Supported capabilities vs. deferred scope

| Operation | SCID v3 (`.si3/.sn3/.sg3`) | SCID v4 (`.si4/.sn4/.sg4`) | SCID v5 (`.si5/.sn5/.sg5`) |
|---|---|---|---|
| Read existing databases in place | Supported | Supported | Supported |
| Browse, headers, owned logical read & stream | Supported | Supported | Supported |
| Typed queries, counts, ordered pages, witnesses | Capability-dependent | Capability-dependent | Capability-dependent |
| Ordinary & prepared opening exploration | Supported | Supported | Supported |
| Create fresh native database (staged export) | Deferred | Supported (`si4_export`) | Deferred |
| In-place mutation, deletion, or compaction | Deferred | Deferred | Deferred |

**Explicitly deferred (not in 0.3.1):** fresh SI5 database creation, existing-database editing/deletion/compaction, persistent sidecar indexes, a standalone CLI, and deeper [PgnVault](https://github.com/forceply/pgnvault) 0.2.0 shared PGN writer integration (deferred for separate ScidVault integration and qualification).

Keep all three companion files together. Read access is not transactionally isolated from external writers: prevent concurrent mutation and reopen after external changes. Use the [user guide](docs/user-guide.md) for capability discovery, encoding selection, and resource limits.

## Get started

Requires Rust **1.88+**. Add to `Cargo.toml`:

```toml
[dependencies]
scidvault = "0.3.1"
chessdb = "=0.5.0"
gigachess = "=0.6.1"
```

Open an existing database and count games directly:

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

Pass the index path (for example `games.si5`), not a companion file. For fresh SI4 export, use `scidvault::si4_export::create` or `create_with_policy` with canonical `PlayableRecord` values and a new destination directory.

## Performance highlights (0.3.0)

### Interactive opening exploration on 1,000,000 SI5 games

Measured on `1,000,000` independently imported Lichess SI5 games (`66,636,922` moves, `11,676,264` comments, `3,003,555` NAGs; 3 samples, peak process RSS `110.6 MiB`). Prepared sequences include one-time preparation cost; already-prepared queries are reported separately:

| Workload (1M SI5) | Matches | Ordinary sequence | Prepare | Prepared sequence | Speedup | Already prepared | Retained memory |
|---|---:|---:|---:|---:|---:|---:|---:|
| Dense root | 1,000,000 | 16.81 s | 2.85 s | **2.93 s** | **5.73×** | 89.88 ms | 16.0 MiB |
| Sicilian (`e4 c5`) | 115,756 | 17.79 s | 3.00 s | **3.02 s** | **5.89×** | 17.90 ms | 2.0 MiB |
| Selective player | 81,820 | 2.17 s | 354.9 ms | **367.0 ms** | **5.91×** | 12.24 ms | 2.0 MiB |

Preparation is explicit, snapshot-bound, and bounded by `OpeningPreparationLimits`; it is not an automatic speedup for one-off queries.

### Native SI5 comparison with official SCID (C++)

Same-runner hosted comparison across 1K, 25K, 100K, 1M, and Rich 1K SI5 corpora with verified physical and owned oracle parity (`0.3.0` vs. `0.2.0` and official SCID `4a0d9356`; 5 samples/arm at 1M, 30 samples/arm on smaller tiers):

| SI5 operation (1M games) | ScidVault `0.3.0` | vs. `0.2.0` (`B/A`) | Official SCID (C++) | Peak RSS (`0.3.0` / SCID) |
|---|---:|---:|---:|---:|
| Open + native headers | **466.8 ms** | 1.004× (neutral) | 1,640.9 ms | **92.8** / 177.0 MiB |
| Open + owned mainline | 10.39 s | **0.912× (−8.8%)** | **4.48 s** | **94.8** / 552.6 MiB |
| Open + fast mainline\* | 3.87 s | **0.854× (−14.7%)** | **2.54 s** | **93.9** / 552.4 MiB |
| Open + full tree | 10.77 s | **0.915× (−8.5%)** | **4.90 s** | **94.8** / 552.6 MiB |

At 1M games, ScidVault opens and scans headers **3.51× faster** (median open alone: `59.8 ms` vs. `1,304.5 ms`) while using **5.83× less peak process memory** on full-tree traversal (`94.8 MiB` vs. `552.6 MiB`).

*\*Workload distinction:* Official SCID's fast-mainline `GameView` trusts stored move bytes without full move-legality or king-safety checking, whereas ScidVault validates every move fail-closed through `GigaChess` (this difference is largest on annotation-heavy rich corpora: `16.10 ms` vs. `1.98 ms`). Narrowing the residual owned-tree and checked-replay gap is scoped for 0.4.0 via borrowed/streaming `ChessDB` projections and verified role-hinted replay.

Full 30-block paired query tables (including 95% confidence intervals, all preserved unfavorable cells, 5M/10M exhaustive capacity receipts, and parallel scaling) are documented in [docs/performance-0.3.md](docs/performance-0.3.md). Historical 0.2.0 SI4/SI5 comparator diagnostics remain in [docs/performance-0.2.md](docs/performance-0.2.md).

## Architecture

ScidVault is a native storage driver, not a proprietary database format.

| Layer | Responsibility |
|---|---|
| ScidVault | Native SCID file access, checked decoding, metadata, search, opening exploration, and staged SI4 export |
| [ChessDB](https://github.com/forceply/chessdb) | Shared typed query, record, capability, cancellation, and pagination contracts |
| [ChessDB Exec](https://crates.io/crates/chessdb-exec) | Reusable zero-copy move-event execution primitives without coupling storage engines |
| [GigaChess](https://github.com/forceply/gigachess-rs) | Chess rules, `Board96` positions, checked `replay-foundation`, and compact 16-bit `moves2` |

## Verification and boundaries

ScidVault 0.3.0 is qualified through 19-job hosted archive qualification across six OS/architecture pairs (`linux`/`macos`/`windows` × `x64`/`arm64`) plus Rust 1.88 MSRV, six-platform native database interchange, independent SI3/SI4/SI5 & Scid vs. PC conformance, storage-exhaustion fault recovery, ASan coverage-guided fuzzing (200k runs), 5M/10M exhaustive capacity parity, and isolated non-migrating consumer probes. Public CI uses admitted public and synthetic corpora only (no private corpus on public runners).

- [Project page on ForcePly](https://forceply.com/libraries/scidvault)
- [User guide and API examples](docs/user-guide.md)
- [0.3.0 performance and qualification](docs/performance-0.3.md) · [Historical 0.2.0 performance](docs/performance-0.2.md)
- [Changelog](CHANGELOG.md) · [Roadmap](docs/roadmap.md)
- [Provenance](docs/provenance.md) and [third-party notices](THIRD_PARTY_NOTICES.md)

## Acknowledgments and license

We gratefully acknowledge [Brett](https://github.com/Lakis01/Brett), by Markus Hinterreiter and contributors, for its independent MIT-licensed SCID implementation. ScidVault adapts selected permissively licensed native format code with original authorship and notices retained; see [docs/provenance.md](docs/provenance.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). External SCID implementations serve as independent executable comparators; no endorsement is implied.

ScidVault is independent of Brett, SCID, SCID vs. PC, and BlindBase. Licensed under the [MIT license](LICENSE).

## ForcePly ecosystem

ScidVault is the native SCID driver, not a new storage format.

- [ChessDB](https://github.com/forceply/chessdb) — Shared typed query, record and capability contracts.
- [GigaChess Rust](https://github.com/forceply/gigachess-rs) — Native chess rules, Board96 and moves2.
- [CBVault](https://github.com/itshak/cbvault) — Read ChessBase databases, opening books and archives directly.
- [PgnVault](https://github.com/forceply/pgnvault) — Parse, validate, stream and edit PGN; optional native ChessDB driver.

ScidVault 0.3.1 is built against ChessDB 0.5.0, ChessDB Exec 0.5.0 and the published GigaChess 0.6.1. Prior 0.3.0 used GigaChess 0.6.0. Choose only the libraries you need. Each is independently distributed; check the compatibility matrix before combining different published Rust versions.

[Explore ForcePly](https://forceply.com/libraries) · [Architecture and compatibility](https://forceply.com/developers#compatibility)
