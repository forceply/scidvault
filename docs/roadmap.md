# Roadmap

## v0.2.0 — published SI3/SI4/SI5 read & staged SI4 export (2026-12-14)

Published on crates.io (`v0.2.0`, SHA-256 `be894e383d541cd87c919df65ccaeeff4857ef8318941f9fee1d5807d0e5554c`)
with `gigachess =0.5.1` and `chessdb`/`chessdb-exec`/`chessdb-conformance =0.4.0`.
Qualified SCID3/SCID4/SCID5 read, staged SI4 export, native query/opening/prepared
explorer profiles, six-platform runtime/interchange, 10M SI4/SI5 capacity parity,
and permanent Brett/official SCID comparative baselines. See
[docs/performance-0.2.md](performance-0.2.md).

## v0.3.0 — ForcePly 0.5/0.6 foundation & native performance convergence (current RC)

Tracked by OpenSpec change `qualify-current-foundation-and-native-convergence`:

1. Adopt published `gigachess =0.6.0` (`replay-foundation`), `chessdb =0.5.0`,
   `chessdb-exec =0.5.0`, and `chessdb-conformance =0.5.0` with exact checksums,
   single nominal type identity, pure-Rust MIT tree, and Rust 1.88 MSRV.
2. Recover admitted public golden tests, typed material dispatch, metadata/date
   count specialization, and cancellation-preserving opening membership.
3. Execute a bounded profiling-led SI5 traversal optimization pass (checked
   replay via `play_fast_event_independent`, `codec.rs` hot-loop cleanup,
   `logical_reader.rs` scratch/empty-pass reductions, and `chessdb-exec 0.5.0`
   `advance_event` + `residual_mainline_kernel`), keeping only verified winners
   and documenting residual gaps honestly.
4. Requalify six-platform/MSRV/conformance/writer/interchange/fault/fuzz,
   paired 25K/100K/1M benchmarks, targeted 5M/10M capacity gates, isolated
   PlyBridge/BlindBase consumer probes, and generalized tag-triggered release
   workflows before owner publication signoff.

## Deferred scope (0.4.0+ — separate owner-approved proposals)

- **Further SI5 owned-tree and checked-replay convergence (0.4.0 follow-up):**
  Evaluate arena/flat-node or borrowed-tree projection APIs in `ChessDB`,
  optional verified opcode-to-board fused transitions without weakening full
  legality validation, and dedicated matched-search C++ comparator harnesses.
- **SCID5 fresh creation:** Separate acceptance gate, all representable logical
  records, native companion creation, explicit loss receipts, fault recovery,
  and independent reopen. No SI4 intermediary.
- **Existing-database mutation, deletion, and compaction:** Separate crash-safe
  transactional design.
- **Persistent sidecar indexes / standalone CLI:** Out of scope for 0.3.0;
  require explicit owner-approved proposals.

## Mandatory gates

Every release candidate requires strict OpenSpec validation, Rust 1.88 MSRV,
`fmt`, strict Clippy, locked tests, lawful versioned corpora, independent
logical oracles, permanent equivalent comparators, paired regression gates,
downstream consumer smoke checks, independent engineering review, and explicit
owner acceptance before merge, tag, or publication.
