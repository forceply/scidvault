# Qualification plan — v0.2.0

## Owner milestone order

Complete independently validated full SI5 reading and shared-contract
coverage first; establish automated tests and executable benchmark
infrastructure during that milestone. The maximum-performance phase
follows complete correctness qualification. Keep measured regressions
open and visible rather than prematurely selecting an implementation.
The living executable gate and competitor admission matrix is
docs/qualification/scid5-benchmark-admission.md. A raw or partial
reader comparison is never a full-reader ranking.

## Baselines and evidence discipline

Freeze the accepted v0.1.0 commit, official ChessDB/GigaChess releases,
compiler/flags and each external producer/reader. Recover existing
qualification receipts and protocols, including cross-library-performance
ledger F01–F18, then update them to reflect actual accepted revisions.
Earlier physical SI5 experiment is a diagnostic baseline only.
Pin every external build and corpus. CI artifacts contain public/authored
aggregate evidence, not private games. Every gate reports revision, build,
workload, exact counts/digests, result, machine metadata and limitations.
No placeholder or compile-only result counts as executed native runtime.

## Q1 — Independent physical and logical correctness

- Existing 8192 arbitrary SI5 row roundtrips; selective vs full decoder
  equality for all fields. Authored raw boundaries for all field widths,
  partial rows, empty base, wrong companion, overflow, zero-length and
  block crossing; 47-bit range arithmetic plus actual >4 GiB sparse-file
  read with byte-identical logical result at a low offset.
- Typed names: long/empty names, Unicode, explicit encoding, multibyte
  varints, truncation/overflow, interleaved known and unknown database
  info, repeated updates, invalid references, malformed/duplicate name
  disposition. Compare native IDs, history and latest values independently.
- Official pinned SCID producer and independent export: authored,
  rich 1k, held-out real prefix, pathological legal trees and Chess960
  cases in separate jobs. Include older producer where reproducible and
  relevant; document exact compatibility envelope. Coxswain's paired
  native fixtures can be used only after rights admission; otherwise
  generate our own equivalent paired fixtures. Scid vs. PC is a retained
  SI4 regression oracle, not assumed SI5 support.
- Chess960: reproduce historical failing row first; generate all 960
  starting layouts, both colors/sides of legal castling geometries,
  subsequent rook/king moves and captures, nested alternatives, EP,
  promotion, null moves and non-default numbering. Compare canonical
  moves2/Board identity, full tree and annotation attachments; fixture
  import/reopen differences must be localized rather than normalized away.
- Metadata: exhaustive rating kind/value/boundary tests, dates including
  malformed/partial values and independent event dates, ECO extensions,
  score, flags, annotation count ratings, modulo plies and replay count,
  all raw provenance. Compare borrowed and owned facts and actual header
  output; oracle PGN omissions are separate raw-field checks.
- Explicit active/deleted selection, missing/unsupported/corrupt fact
  handling, stable original IDs, read-only source fingerprints.
- Native conversion from SI5 to accepted targets: exact logical
  equivalence on representable ordinary/annotated records, variant-capable
  destination for Chess960, expected strict refusals and independently
  verified authorized-loss receipts. Do not enable SI5 writer.

Pass: exact equality for every supported comparison and independently
expected error. No tolerated unexplained mismatches or silent loss.

## Q2 — Query and interoperability matrix

Use the accepted ChessDB reference and an independently authored oracle
for edge cases. Test empty, sparse, dense and mixed standard/960
collections; metadata-only, exact and Boolean mixed predicates;
material/role/fragment/pawn/existence/terminal; annotation membership;
inclusive windows, FEN-relative and record-relative numbering,
persistence, mirroring where supported, mainline/all variations,
initial/terminal/null/castling positions; witness path identity and
multiplicity. Count-free first/resumed pages, all supported sort keys,
exact totals, duplicate sort keys and stale/cross-handle cursors.
Opening first occurrence, continuation, terminal and independently
aggregated stats with filters; verify complete pagination and counts.
Run prepared/unprepared and eligible serial/parallel paths.
Test actual downstream CLI and PlyBridge/BlindBase-compatible usage with
the accepted registry-only API; distinguish real downstream integration
from smoke examples. Unsupported capabilities must fail before scanning.
Pass: identical IDs, ordering, totals, witnesses, continuation/statistics
and error semantics; no fabricated result or duplicate evaluation.

## Q3 — Resources and robustness

Extend existing deterministic mutation/property suite and isolated
coverage-guided ASan target with SI5 index/name/body paths and high
offsets. Keep synthetic seeds and pinned tools. At least 200k iterations
or 180 seconds bounded hosted diagnostic, retain actual iteration and
coverage data; rerun failures with authored regression tests. No claim
of exhaustive safety. Test source replacement/truncation and stale
sessions, invalid budgets/worker bounds, failed preparation atomic
publication, cancellation before/during long reads/decodes and active
parallel preparation/count, same-handle retry and worker cleanup.
Record raw+decoded name/index memory, retained cache capacity, worker
scratch/windows/stacks, peak RSS and allocations on actual workloads.
Document per-handle vs process-wide limits. Actual source fingerprints
before/after; no externally writable mapping assumptions.

## Q4 — Lawful corpus manifest and capacity

Reuse CC0 Lichess archives, checksums and exact prefix manifests from
v0.1. Use independently created SI5, not ScidVault or an SI4 intermediary.
1k, 25k, 100k, 1M, 5M and practical 10M+ real games; rich 1k/25k/100k
where feasible, authored and generated variant/pathological cases.
Use a common logical subset/projection for cross-format comparisons;
SI5-native capacity can additionally test original distinct Site URLs
and high offsets without the SI4 Site-only normalization. Label and
fingerprint these corpora separately; no repeated games to reach scale.
Use existing consecutive archive sources and retain native sizes and
source/projection/producer hashes. No Lumbra/Gaby/third-party fixture
redistribution absent confirmed rights. Authorized private assets stay
local; adapt the local receipt harness for SI5 and provide independent
installed application comparison instructions. If practical large tier
hits runner/native limits, record exact failure and seek an owner
decision rather than silently marking pass.

## Q5 — Comparative benchmark and regression protocol

Maintain the existing SI3/4 baseline, compare SI5 vs independently
compiled SI5 research baseline when operation equivalent, official
SCID and admitted external readers (Coxswain/Brett/new candidates) only
for supported matching operations. Benchmark PGN-mediated and native
execution separately. For common ForcePly comparison use the same
logical corpus, ChessDB query/witness contract and workers across
CBVault/PlyByte/ScidVault. If no valid baseline exists, label N/A and
establish a repeatable native checkpoint.

| Workload | Required measurements |
| --- | --- |
| Cold/warm open and name/index preparation | latency, allocation count/bytes, peak RSS, retained sizes, native disk footprint |
| Header lookup and full scan | random/sequential, selective metadata fields, borrowed vs owned |
| Native record retrieval | physical and logical complete trees, annotated vs plain, random and sequential |
| Search | exact IDs/count/first/resumed page, broad/selective predicates, material/fragment/annotation/variation/persistence; prepared and unprepared |
| Opening | exact count, rows, stats, filtered and unfiltered; separate continuation work |
| Preparation | dictionary/postings/certification build time, retained/peak memory, admission and amortization |
| Parallel | 1/2/4/8 within runner capacity, worker startup, cancellation, RSS, CPU count and actual speedup |
| Conversion FROM SI5 | equivalent target record/byte throughput, exact loss and fidelity, peak RSS |

Run paired independent release binaries with identical compiler flags,
runner, workers, corpus and verified result fingerprint. At least 30
samples per arm, randomized A/A2/B rounds, at least five rotated
measurement pairs; retain all raw samples, paired ratios, median,
p95/p99 and repeat spread, peak resources, environment. Separate
process and warm-session measurements, exclude preparation only when
reported separately. Capacity-only 5M/10M focused five-pair diagnostics
are not exhaustive regression gates. Reproduce inconclusive results;
no credible regression accepted without specific owner authorization.
Do not select an optimization merely from synthetic or same-binary
prepared/unprepared numbers. Retain negative results and justify any
new threshold/cache/dispatch. Compare v0.1 SI3/4 hot paths directly
against the proposed v0.2 candidate, including writer and unprepared
metadata paths affected by shared changes.

## Q6 — Hosted CI and final review

Reuse the current OpenSpec, Rust checks, independent/historical
conformance, native runtime/interchange, metadata, comparative,
million/large, resources, deterministic robustness/fuzz and writer
regression workflows. Extend relevant paths and add SI5-specific
producer/oracle cases. Execute native Linux/macOS/Windows x64/ARM64
runtime and producer-to-consumer interchange using qualified native
files; report unavailable runners or compile-only coverage separately.
No heavy tests or large corpus downloads on aiserver. Verify fmt,
strict Clippy, locked tests, strict OpenSpec, package/registry dependency
smoke, downstream CLI and source/license notices. Maintain reproducible
support matrix, known limitations, native capabilities and loss policy.
Review each result; include exact Actions URLs and machine-readable
receipts. Independent review and owner approval are mandatory before
merge/archive/publication. No task is complete merely because CI was
scheduled. Final v0.1 pin and acceptance must be recovered, never inferred.
