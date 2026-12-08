# Design — permissive-first complete SCID5 reader

## 1. Authoritative baseline and ownership

Start on the isolated v0.2 worktree/branch, initially 7fddfa3 with the
740ea43 audit. Read docs/research/scid5-permissive-first.md,
docs/qualification/scid5-disposition.md, v0.1-preintegration.md,
cross-library-performance-ledger.md and the active v0.1 change.
Existing SI5 research (adeb387) is the first implementation candidate,
not a production capability. The prior independent run 48007857821
passed five authored records and failed at Chess960 record 28 of 112.
Recover exact evidence; do not guess that the failure is in GigaChess
or in the oracle. Keep all active v0.1 implementation and qualification
work intact. Rebase/merge the accepted v0.1 only as a coordinated
checkpoint, retaining legitimate subsequent changes.

## 2. Reuse admission and order of execution

A functionality ledger is a prerequisite to adaptation. For each area
record existing code, required semantics, gaps, candidate paths/pins,
license and provenance, dependencies, tests, expected cost, decision,
acceptance evidence and upstream contribution opportunity.

Priorities in order:
1. Reuse qualified ScidVault/ForcePly primitives and exact MIT upstream
   modules (official codec_scid5.h and bytebuf.h, pinned in audit);
   identify available drop-in improvements and already-covered behavior.
2. Evaluate Coxswain's pinned MIT Rust reader and independently authored
   tests, Brett updates and other permissive sources. Compare actual
   semantics, not README claims. Seek upstream fixes/cooperation.
3. Check file-level permissive grants within mixed-license projects;
   seek permission or isolated permissive modules for uncertain/copyleft
   implementations. Do not use incompatible code as production source.
   Isolated executable oracles remain allowed, no runtime link.
4. Only after exhausting those avenues, document essential gaps and
   proposed independently authored clean-room work for owner approval.
   Maintain documented separation of specification/oracle observations
   from implementation. Defer expensive novel reverse engineering and
   nonessential features. Never silently drop a required capability.

Refresh discovery at milestone boundaries, including package registries,
source imports, renames/transfers, upstream changes and newly published
implementations. Verify actual license, full selected-path history,
contributors and fixture rights before import. Preserve notices,
original attribution and modifications; no wholesale app import or
second chess engine. The existing audit is a starting registry, not
proof of exhaustive discovery.

## 3. Physical format boundary

Use a native borrowed SI5 row view with selective access, and an explicit
format dispatch. Keep SI3/4 hot paths specialized; select the generation
once at an appropriate boundary, not on every decoded move. Evaluate
static dispatch or small format-specific adapters before adding trait
objects, duplicated evaluators or expanded universal owned headers.

| Component | Native requirement |
| --- | --- |
| SI5 index | 56-byte little-endian rows, no header; exact row count, reject trailing partial rows, all 14 words/fields preserved |
| IDs | 28-bit white/black/event; 32-bit site; 31-bit round; high round bit variant; native sequential IDs, not compacted UI indices |
| Locations | 47-bit offset, 17-bit body length, checked addition/usize conversion, native block/length constraints; do not inherit SI4 offset limit |
| Namebase | length/type varint, four name kinds plus DB-info, append-only order, typed ID resolution, bounded raw spans and explicit invalid/duplicate/unknown disposition |
| DB info | preserve raw history and latest recognized value semantics, unknown keys retained as evidence; no shift in name IDs |
| Metadata | absolute packed game/event dates, native rating type/value, ECO extension, score, flags, annotation-count ratings, reported ply count, stored-line/material/home-pawn data |
| Bodies | native tag section, optional FEN, physical move opcodes, branch markers, NAGs and comments, direct GigaChess Board96/moves2 |

Do not equate nominal native range with a practical allocation limit.
Verify duplicate name behavior, unknown type vs unknown info key,
malformed/overlong varint policy and date validity against the MIT
implementation and independent producer observations. Preserve raw
native provenance. Validate offset boundary and >4 GiB actual file
reads, sparse files on supporting runners, not only arithmetic tests.
Document qualified producer versions (including historical SI5.1 and
modern SI5.2 where obtainable); headerless format cannot prove producer
version from file extension alone. Do not claim all historical variants
without evidence.

## 4. Source, memory and text

Reuse current companion resolution, immutable-by-contract stamps,
checked positional IO and bounded sequential windows. Retain handles;
do not reopen for each record or load entire SG5. Evaluate raw names
plus compact spans, streamed or mapped index, and bounded alternatives
against the existing source abstraction; account for actual retained
capacities and peak RSS, not just logical element size. Never assume
mapping is inherently faster; concurrent external mutation remains
unsupported and must not introduce unsound access. Budget index,
names, decoding scratch and optional caches separately, include
admission failures and cancellation. Preserve Windows and Unix IO
behavior; benchmark worker ceilings and startup overhead.

Reuse the accepted explicit text policy. Establish actual SI5 encoding
contract from producers; distinguish valid UTF-8, selected legacy
interpretation, missing and undecodable. No silent trimming, replacement,
clamping, automatic guessing or partial malformed record acceptance.
Use borrowed raw data until owned logical values are requested.

## 5. Canonical metadata and records

Use the official ChessDB release after v0.1 acceptance, including
canonical ExactPosition::piece_bb and final typed metadata/borrowed
contracts. No serialized-key offset dependencies or transitional aliases.
Native facts and owned views must agree, including supported but absent
rating kinds vs unsupported kinds vs malformed values. One authority for
ratings/counts/score, not repeated vectors for absent values. Report
annotation summary ratings and modulo-1024 reported plies as format
evidence, not exact replay counts. Preserve both dates, ECO subdivision,
raw flags and all semantically relevant additional tags. Distinguish
active/marked-deleted and selected physical records. Handle-local IDs and
snapshot-bound cursors do not change when deleted rows are skipped.

Direct move traversal uses existing GigaChess and validated native
piece lists. Explicit variant and FEN/tag declarations must be reconciled
with independently verified producer rules. Qualify all 960 starts and
legal castling geometries (both colors/sides, stationary king/rook,
swapped origins and subsequent moves), normal custom starts, promotion,
EP, null moves, branch-local state and initial/terminal positions.
Diagnose historical record 28 failure with raw variant bit/tag/FEN,
producer export and independent expected moves before fixing. No
fallback to standard castling or guessed variant.

Reuse existing annotation target/attachment machinery. Test initial,
before/after move and variation comments, NAGs, nested/sibling trees,
empty variations and sparse/dense/hybrid layouts; preserve raw structured
comment text. If official logical contract cannot represent valid native
structure, explicitly identify the gap and coordinate a shared solution;
do not fabricate equivalence or silently discard valid data. Keep
resource-limit errors distinct from unsupported and malformed cases.

## 6. Shared query and interoperability contract

Expose all read operations qualified in accepted v0.1 and applicable to
SI5: record streams, selected reads and catalogue; typed header and
Boolean metadata queries; exact positions, fragments, material, role/pawn
predicates, existence/terminal, windows/numbering/persistence, variations,
annotations; stable count-free/ranked pages and exact counts; first/all
occurrence witnesses; opening first mainline membership, continuation
rows and aggregate stats, separately executable. Validate unsupported
predicates before work, preserve source-order errors and cancellation.
Chess960 identity includes variant and castling rights; no alias to
standard identity. Verify standard/960 mixed corpus results against
independent reference queries and authored expected witnesses.

Reuse native postings, prepared membership certificates, compact
annotation matching, bounded parallel counts/preparation and separate
count/stat/row execution where semantics permit. Native stored summaries
cannot be trusted for negative pruning until independently validated.
Restrict home-pawn/start certificates to their proven domain; custom
starts/960/ambiguous evidence fall back. No mandatory additional
persistent index or automatic worker policy without qualification.
Preserve unprepared fast paths, cancellation, failure publication
semantics and per-handle resource admission. Share new measured findings
through the existing sibling OpenSpec proposals, not speculative code
changes in their main branches.

Conversion FROM SI5 uses canonical borrowed/owned records through the
existing accepted driver/target contracts. Test representable standard
records into SI4/PlyByte/other available accepted destinations and
Chess960 into variant-capable targets. Strictly reject unrepresentable
target metadata, variant, limits and annotation attachments; separately
enumerated authorized losses and per-record receipts. No intermediate
PGN, no SI5 create/modify path. PGN may be an independent oracle at
the text boundary; compare raw facts that PGN cannot represent separately.

## 7. Qualification and release

See qualification-plan.md for executable workload, corpus, evidence and
regression gates. Reuse existing CI scripts and protocol rather than
inventing new infra unnecessarily. Separate authored/rich/geometry gates
so one failure does not mask others. Execute heavy qualification only
on hosted GitHub CI. v0.1 branch and acceptance status remain independent.
Provisional research tests cannot establish public read support.

## 8. Alternatives and decisions

- Wholesale Coxswain reuse: rejected as production pipeline (PGN, partial
  decoding, metadata loss); selected test ideas and superior techniques
  remain candidates under provenance admission.
- New independent move engine / general SI4 intermediate: rejected.
- Mmap-only or whole-file reader: not selected; bounded existing access
  is the baseline, alternatives require resource and performance evidence.
- SI5 creation in same milestone: deferred to independent subsequent
  acceptance. No record-writing paths enabled in v0.2.
- Hard reverse engineering before the permissive audit: rejected by
  owner direction. If an essential gap remains, report it and obtain
  explicit approval or keep release blocked.
