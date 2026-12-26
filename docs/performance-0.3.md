# ScidVault 0.3.0 performance, convergence, and qualification

This report records the measured attribution and qualification evidence for
ScidVault **0.3.0** (`gigachess =0.6.0` with `replay-foundation`, `chessdb =0.5.0`,
`chessdb-exec =0.5.0`, `chessdb-conformance =0.5.0`) compared against published
ScidVault **0.2.0** (`v0.2.0`, source `689aedfc2c05d72fe569c0195e309b586d9c8fd4`)
and official native C++ SCID (`4a0d935680980ef135db089d7292bac18f76b1ca`).
Historical 0.2.0 evidence remains preserved separately in
[docs/performance-0.2.md](performance-0.2.md).

## 1. Stage A — Dependency-only foundation attribution

Dependency-only candidate `7b76f810a0ccec5e9de10ef75d47df6af1e8101b` (checkpoint
`c3ef79863f5807eb33bc40fb6200ea26574549ea`) pinned exact published registry
`gigachess =0.6.0` and `chessdb`/`chessdb-exec`/`chessdb-conformance =0.5.0`
before any native driver optimizations.

* Hosted 25K + rich checkpoint: runs `51609414503` (`cpp-smoke`) and `51609418848` (`query`), documented in [docs/qualification/scidvault-030-stage-a-20261225.md](qualification/scidvault-030-stage-a-20261225.md).
* Hosted 1K / 25K / 100K / 1M / rich foundation attribution: run `51775493076` (5/5 jobs succeeded, identical output digests across `A`, `A2`, `B`, `official`, and `qt-scid`).

| SI5 Tier | Operation | Published `0.2.0` `A` | Control `A2` | Stage A `B` | Official SCID | QtScid |
|---|---|---:|---:|---:|---:|---:|
| **1K** (30) | Header | 0.583 ms | 0.586 ms | 0.593 ms | 1.125 ms | 1.232 ms |
| **1K** (30) | Owned mainline | 12.983 ms | 13.046 ms | 13.117 ms | 4.433 ms | 22.056 ms |
| **1K** (30) | Fast mainline | 6.392 ms | 6.282 ms | 6.564 ms | 2.161 ms | 2.228 ms |
| **1K** (30) | Full tree | 13.562 ms | 13.405 ms | 13.584 ms | 4.714 ms | 22.519 ms |
| **25K** (30) | Header | 11.332 ms | 11.330 ms | 11.353 ms | 21.938 ms | 21.992 ms |
| **25K** (30) | Owned mainline | 285.587 ms | 284.998 ms | 284.212 ms | 96.724 ms | 547.724 ms |
| **25K** (30) | Fast mainline | 114.574 ms | 114.621 ms | 115.246 ms | 47.171 ms | 46.397 ms |
| **25K** (30) | Full tree | 292.882 ms | 293.040 ms | 290.935 ms | 103.310 ms | 553.373 ms |
| **100K** (30) | Header | 45.260 ms | 45.151 ms | 45.074 ms | 87.743 ms | 88.808 ms |
| **100K** (30) | Owned mainline | 1,010.414 ms | 1,008.607 ms | 998.057 ms | 376.305 ms | 1,847.089 ms |
| **100K** (30) | Fast mainline | 440.082 ms | 438.479 ms | 439.696 ms | 192.417 ms | 185.403 ms |
| **100K** (30) | Full tree | 1,028.219 ms | 1,049.820 ms | 1,027.546 ms | 392.193 ms | 1,857.084 ms |
| **1M** (5) | Header | 471.78 ms | 470.58 ms | **469.06 ms** | 1,663.93 ms | 1,677.33 ms |
| **1M** (5) | Owned mainline | 11,453.45 ms | 11,472.08 ms | **11,416.76 ms** | 4,567.72 ms | 22,748.83 ms |
| **1M** (5) | Fast mainline | 4,530.79 ms | 4,526.32 ms | 4,555.25 ms | 2,638.03 ms | 2,520.18 ms |
| **1M** (5) | Full tree | 11,904.49 ms | 11,908.09 ms | **11,879.30 ms** | 5,192.21 ms | 23,445.94 ms |
| **Rich** (30) | Header | 0.594 ms | 0.598 ms | 0.613 ms | 0.894 ms | 1.044 ms |
| **Rich** (30) | Owned mainline | 78.867 ms | 78.710 ms | 78.961 ms | 35.299 ms | 228.285 ms |
| **Rich** (30) | Fast mainline | 30.857 ms | 30.865 ms | 31.098 ms | 3.002 ms | 4.229 ms |
| **Rich** (30) | Full tree | 105.151 ms | 105.238 ms | 106.126 ms | 48.864 ms | 241.362 ms |

*Conclusion:* Adopting `gigachess 0.6.0` + `chessdb 0.5.0` alone is performance-neutral across 1K–1M SI5 tiers without regressions.

## 2. Stage B & Stage C — Retained vs. rejected optimizations

### Retained changes
1. **Public query goldens (`c8b421cc` + expanded authored/Chess960 coverage):** Restored `tests/public_query_golden.rs` and added authored annotation/variation/witness and Chess960 `geometry.si5` paged-count checks (`be572f01`).
2. **Typed material dispatch & `chessdb-exec 0.5.0` zero-copy events (`60d933c2` + `147852a4`):** Retained typed `MainlineKernel::Material` dispatch, added `residual_mainline_kernel()` / `evaluate_metadata_prefix()` for `Metadata AND Board` conjunctions, and switched mainline kernels and general mainline ID scans to `advance_event(MoveEvent)` + `observe_mainline_id_board_and_stop`, eliminating per-ply 96-byte `before: Board` copies.
3. **Metadata/date direct count specialization (`91e79561`, in `be572f01`):** Static `RowView::packed_date::<EVENT>()` and `direct_metadata_count()` for IDs-only rating and dictionary-name totals.
4. **Cancellation-preserving opening count (`c2d92e03` / `8ca6d9f3`, in `be572f01`):** Unit-specialized `first_impl` (`contains_with_continuation_poll5`) preserving exact per-event cancellation polling and malformed-suffix error order.
5. **Native SI5 checked replay & owned projection pass (`147852a4`):**
   * Enabled zero-dependency `gigachess =0.6.0` feature `replay-foundation` and switched `!CACHES` replay in `src/codec.rs` to `Board::play_fast_event_independent` (O(1) `GEOMETRY` + ray-filtered king-safety check + fused `MoveEvent`) with `PieceLists::apply_decoded_sq`.
   * Direct single-byte `Cursor::byte()`, guarded `followed_by_variation()` + cold suffix walker, and `parent_valid: bool` avoiding 232-byte `Option<State>` writes on variation-free plies.
   * Reused `lines` buffer in `logical_reader::Scratch`, skipped `attach()` when `comments.is_empty()`, skipped `normalize()` when variation-free, skipped empty tag lookups, and used a fixed `EXTRA_RATINGS: [RatingKind; 6]` constant.

### Rejected / withdrawn experiments
* **`ExactPositionProbe` inside shallow/uncertified exact and opening loops:** Measured +10% to +31% regressions on local `rich5k` (`date_opening_count` 1.312x, prepared `exact_count` 1.101x) because `ReachSignature::unreachable_from` executes 12 bitboard popcounts per check without being able to terminate early on uncertified bodies. Withdrawn before committing Stage C.
* **Extra `!FACTS` special-move branch inside `scan_control`:** Inflated loop code size and regressed local prepared `exact_count` (`1.267x`) because `play_fast_event_independent` already isolates special moves in a `#[cold]` path. Withdrawn before committing Stage C.

## 3. Stage C hosted measurements (Rich 1K verified; 25K/100K/1M final RC qualification in progress)

Measured on Stage C commit `147852a41938916a5ef0fa94fd5d7cf6be99bacd` versus published `0.2.0` (`689aedfc`) and official C++ SCID (`4a0d9356`):

### Hosted Rich 1K SI5 traversal (run `51793930608`, 30 samples/arm, identical output digests)

| Workload (Rich 1K) | Published `0.2.0` `A` | Control `A2` (`A2/A`) | ScidVault `0.3.0` Stage C `B` | Paired `B/A` | Official SCID |
|---|---:|---:|---:|---:|---:|
| Header scan | 0.603 ms | 0.588 ms (0.975x) | **0.595 ms** | **0.986x** (-1.4%) | 0.863 ms |
| Owned mainline | 77.938 ms | 77.853 ms (0.999x) | **70.339 ms** | **0.902x** (-9.8%) | 35.142 ms |
| Fast mainline | 30.023 ms | 29.917 ms (0.996x) | **25.776 ms** | **0.859x** (-14.1%) | 2.900 ms |
| Full tree | 104.206 ms | 104.442 ms (1.002x) | **96.763 ms** | **0.929x** (-7.1%) | 48.573 ms |

### Hosted Rich 1K paired queries (runs `51793934566` unprepared, `51793938027` prepared; 15 blocks, `exact-output-fingerprint-parity`)

| Workload (Rich 1K) | Published `A` | Control `A2` (`AA`) | Stage C `B` (unprep) | `B/A` (unprep) | Stage C `B` (prep) | `B/A` (prep vs unprep `A`) |
|---|---:|---:|---:|---:|---:|---:|
| `opening_count` | 16,980.5 us | 16,997.4 us (0.9905) | **14,291.1 us** | **0.8387** (-16.1%) | **1,697.0 us** | **0.0977** (10.2x faster) |
| `elo_count` | 21.72 us | 22.07 us (1.0163) | **18.38 us** | **0.8460** (-15.4%) | **17.45 us** | **0.8552** (-14.5%) |
| `opening_statistics` | 16,897.8 us | 16,917.3 us (1.0055) | **15,320.4 us** | **0.8998** (-10.0%) | **1,678.5 us** | **0.0966** (10.3x faster) |
| `opening_first` | 9,535.9 us | 9,654.0 us (1.0155) | **8,783.7 us** | **0.9125** (-8.8%) | **984.7 us** | **0.1002** (10.0x faster) |
| `exact_count` | 13,628.8 us | 13,582.6 us (1.0000) | **12,468.3 us** | **0.9150** (-8.5%) | **1,197.2 us** | **0.0867** (11.5x faster) |
| `exact_first` | 7,571.3 us | 7,597.1 us (1.0070) | **6,958.8 us** | **0.9192** (-8.1%) | **701.3 us** | **0.0933** (10.7x faster) |
| `event_date_count` | 16.14 us | 16.30 us (1.0190) | 16.15 us | 1.0050 | 15.21 us | 0.9923 |
| `metadata_count` | 42.62 us | 42.04 us (0.9721) | 42.42 us | 1.0061 | **22.14 us** | **0.6695** (-33.0%) |
| `date_count` | 23.52 us | 23.28 us (0.9907) | 23.63 us | 1.0089 | 18.83 us | 0.9844 |
| `date_opening_count` | 20.81 us | 20.69 us (0.9856) | 22.52 us | 1.0833 (+1.7 us) | 20.51 us | 1.0275 (+0.7 us) |

### Hosted Rich 1K material queries (run `51793941409`; prep `20.32 ms`, `998` certified, `128 B` retained)

| Workload | Matches | Unprepared median | Prepared median | Speedup |
|---|---:|---:|---:|---:|
| `queenless` | 5 | 13.132 ms | **0.327 ms** | **40.2x** |
| `rookless` | 0 | 13.140 ms | **0.205 ms** | **64.1x** |
| `low-material` | 0 | 13.127 ms | **0.206 ms** | **63.7x** |
| `mirrored-pawn` | 1 | 13.477 ms | **1.446 ms** | **9.3x** |
| `difference` | 37 | 13.068 ms | **0.933 ms** | **14.0x** |
| `all-variations-fallback` | 12 | 25.697 ms | 25.736 ms | 1.0x (fallback) |

*Note:* 25K/100K/1M paired benchmarks, 30-block query qualification, prepared explorer tiers, and targeted 5M/10M capacity gates on the final 0.3.0 release candidate SHA are tracked in the release qualification runs and updated upon completion.

## 4. Residual gap against official native C++ SCID & 0.4.0 follow-up

ScidVault continues to lead official native C++ SCID strongly on **header opening/scanning** (3.5x faster at 1M: ~469 ms vs. 1,664 ms) and **peak memory** (~5.8x lower full-tree RSS at 1M), and Stage C narrowed body-traversal latency by **7-14%** on rich SI5 without weakening validation. A structural ~2.0-2.5x traversal gap remains on owned mainline and full-tree scans (and a larger diagnostic gap on `fast-mainline`, where official SCID's `GameView` does not perform ScidVault's full checked move/king-safety legality admission).

### Measured causes of the residual gap
1. **Per-move full legality validation:** ScidVault validates every move's piece geometry and post-move king safety through `GigaChess` (rejecting illegal or corrupt streams fail-closed), whereas official SCID's `GameView` trusts stored move encodings during fast scans.
2. **Owned `chessdb::record::Game` tree allocation shape:** `logical_reader::project_native` constructs per-game `Header` strings, `BTreeMap` tags, `RecordAttributes` + boxed `AdditionalMetadata`/`MetadataDetails`, and per-move `Node` structs containing three empty `Vec` headers (`before`, `after`, `nags`, plus `alternatives`), followed by `scid5_native_baseline` replaying the owned `Line` a second time to feed the hash sink.
3. **Dual piece-representation updates:** Every move updates both `GigaChess::Board` bitboards and SCID's 16-slot `PieceLists` array/slot map to decode subsequent relative opcodes.

### Recommended 0.4.0 follow-up
* Introduce an optional **borrowed/arena-backed game tree or streaming-visitor projection** in `ChessDB` so consumers that only traverse records avoid per-node heap allocations and double replay.
* Explore a clean-room **verified `PieceLists`-assisted transition** in `GigaChess` (or direct role-hinted checked play) that avoids re-querying source piece roles already known from SCID's slot table while keeping 100% checked legality.
* Add an approved **isolated matched-search C++ comparator harness** (identical active universe, predicate semantics, ordered IDs, and thread count) separate from projection-only diagnostics.

## 5. Correctness, cross-platform, and downstream consumer verification

* **Stage C (`147852a4`) hosted green gates:**
  * Six-platform `Native physical codec runtime` (run `51793932102`): Linux x64/ARM64, macOS x64/ARM64, Windows x64/ARM64 — **6/6 passed**.
  * `Rust correctness and lint` (`51793932115`), `Independent SCID reader and physical writer conformance` (`51793932120`), `Historical SCID3 independent conformance` (`51793932095`), `Deterministic native parser robustness` (`51793932033`), `Coverage-guided native parser qualification` (`51793932197`), `Native writer storage exhaustion` (`51793932111`), and `Proposed ChessDB metadata projection` (`51793932151`) — all **passed**.
* **Downstream consumer probes (isolated, non-migrating, Rust 1.88, single nominal `gigachess 0.6.0` + `chessdb 0.5.0` identity):**
  * **PlyBridge probe:** Verified `RecordStream` (`Eligibility::Games`) + `serde` `GameId` + `si4_export::create_with_policy` + SI4 reopen parity (`5/5` authored SI5 records exported and reopened with identical move words).
  * **BlindBase probe:** Verified shared `Board96` / `moves2` / SAN + `PreparedOpeningExplorer` + `QueryPages` + `QueryWitnesses` + `RecordRead` parity (`opening_count=2`, `prepared_count=2`, `witnesses=13`, `first_san="e4"`).
