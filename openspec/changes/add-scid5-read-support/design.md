# Design — permissive-first SCID5 read qualification

## Starting point
Separate worktree/branch from v0.1.0, based on 7fddfa3. Existing SI5
research in src/research/scid5.rs (adeb387), official file-level MIT
layout, existing direct Board96/moves2 decoder. Earlier official SI5
geometry run 48007857821 failed at record 28 with UnsupportedVariant;
do not hide that failure or infer the reason without source evidence.
Final dependency migration occurs only after official release.

## Source selection order (hard gate)
1. Recover exact existing permissive implementations and reusable tests,
   inspect history, file license, authorship, dependency boundary and
   actual semantics; reuse what is superior. Keep the source matrix
   current. Prefer upstream fixes/collaboration when relevant.
2. If missing functionality is available in a copyleft or unclear source,
   seek explicit permissive grant or separable permissive module first.
   Otherwise only independent executable oracle/black-box comparisons;
   no source copying or GPL runtime linkage. Clean-room work requires
   separately approved documented separation and independent tests.
3. Defer expensive original investigations unless necessary for a
   complete read capability and explicitly approved by the owner.
   A missing essential feature blocks that capability; no partial public
   SI5 claim. Never import a weaker implementation merely for code reuse.

Source matrix: docs/research/scid5-permissive-first.md. The primary
authoritative codec and ByteBuffer files are explicitly MIT; their
surrounding application and dependencies are not automatically MIT.
Coxswain provides independent MIT Rust reader and strong fixture ideas
but its PGN materialization, truncation tolerance and metadata loss
are unsuitable as the production execution pipeline. Adopt relevant
test ideas and only proven implementation improvements, preserving
the notice for any adapted code.

## Architecture
Format-specific borrowed row view, typed name/info records and variant
state; unified internal semantic projections, direct native move events,
actual annotations, source-local IDs. Do not convert to SI4, rebuild
Board from PGN, or allocate owned header on indexed query. Reuse native
source stamps/positional read/window/lifecycle, query preparation,
name selection, ranked pagination, witnesses, opening operations and
bounded worker/resource policy only where justified by measured parity.
Native SI5 names do not need SI4 front-decoding; compare contiguous
raw name bytes plus bounded span inventory with streaming/mapped access.
Keep 64-bit file arithmetic and no body-sized-by-database allocation.
Do not impose SI4 limits or assume summary reliability. Certification
must use actual variant/standard start and verified native evidence.
Native field authorities: independent absolute dates, typed rating
coverage, exact ECO extension, stored reported count modulo 1024,
annotation count ratings not exact counts, flags and database-info
history; unknown/unsupported/malformed states remain distinct.
No application-defined lossy text normalization. Preserve provenance.

## Milestones
A: provenance freeze, focused physical tests, independent official
SI5 fixtures plus cross-reader and >4 GiB sparse positional reads.
B: native source and metadata projection, canonical variants and actual
complete logical read. Audit changes against v0.1.0 finalized API.
C: existing query/search/opening/witness/accelerator reuse with native
semantic and resource checks; validate any new shared primitives
through living sibling proposals.
D: full held-out, rich, Chess960, malformed/fuzz/cancel/immutability,
6-platform runtime and interchange, 25k/100k/1M/5M/10M lawful corpora;
same-runner equivalent-operation independent comparisons and A/A/B
regression controls on SI3/4 and SI5. Large runs on hosted CI only.
No production merge or publication before review and owner acceptance.

## Explicit non-goals
SI5 create/write, mutation and compaction, arbitrary other variants,
new speculative index formats, clean-room reverse engineering absent
approval, PGN conversion in native reads, public compatibility wrappers.
