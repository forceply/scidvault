# Annotation and physical writer qualification

No format is advertised as complete. This checkpoint introduces an
internal strict annotation traversal and native body re-encoder. It
borrows raw comment bytes and associates them with physical traversal
ordinals (root, moves, variation starts). NAGs retain native u8 values.
No comment strings or owned trees are mandatory for traversal. Sparse
comments, linear dense/hybrid comments, nested and sibling variations,
malformed/missing/extra comment strings and raw bytes have targeted
tests. Repeated/out-of-order markers and ambiguous legacy dense/hybrid
variation comment layouts are explicitly refused, pending independent
historical evidence. Structured clock/evaluation/arrow/square semantics
and shared annotation predicate execution are not yet implemented.
Raw annotation bytes remain preserved, not discarded or converted.

The re-encoder maps canonical moves2 and GigaChess MoveEvent into native
SCID opcodes. Opcode geometry is adapted from the already attributed
MIT Brett source, writer.rs at 61cf21fa; GigaChess remains the chess
authority. It does not copy the compressed moves. It preserves raw tag
and starting-position bytes; writes sparse annotation markers and
comment strings; and refuses nonqualified historical layouts. The
development triplet rewrite retains the original index metadata and
namebase, regenerating record locations/lengths and body bytes. It is
NOT arbitrary logical SCID4 database creation, not an atomic multi-file
publication mechanism, and not a production API. Independent writer
qualification must subsequently cover newly created indexes, namebases,
flags, summaries, metadata, conversion, limits, collision/fault handling.

Local official 1339-game fixture: all 108805 moves, 30 variation starts,
62 comment strings and 5 NAG tokens decoded; re-encoded body bytes
identical for all records; identical native manifests
SHA256 a81e71da944c1d14044e117b7201a027d6c8f0d86fd8d8d0b538ed92c255e792.
This local test is not independent reader validation.

New hosted CI builds pinned official SCID source as a separate executable,
uses the public Tcl interface as an independent writer and reader, and
checks physical rewrites via independent SCID export. It additionally uses
python-chess (CI only) for normalized ordered move/branch, annotation and
selected name/start parity on the original authored fixture and held-out
real games 25001-27000 (not Brett's first 25k). Original official SCID
native fixture is a separate source; exact external export parity is
required, but legacy text normalization is not compared with python-chess.
No GPL code is linked into the ScidVault library. Only aggregate evidence
and fingerprints are uploaded, not native databases or PGN exports.

Remaining: full portable ChessDB records and native semantic annotations;
SCID3 independent historical corpus; full SCID4 logical writer; SCID5
read/write independently; lifecycle and metadata query conformance;
search and explorer; storage limits and fuzzing; richer and million-game
paired performance and independent interchange. No partial capability
is advertised.

## First completed independent gate

Hosted run 47940133624 at a172118 passed all three datasets.
Official SCID generated the authored and held-out native databases and
independently opened and exported every physical rewrite. Byte-identical
game bodies for all 3,344 records, and identical official SCID PGN exports.
Independent python-chess comparison against official export:
5 authored games, 21 moves, 6 variations, 19 comments, 5 NAGs;
2,000 held-out games, 135,606 moves, 1,479 comments, 304 NAGs.
Normalized per-node annotation and move-tree equality, not raw legacy
text equality. The 1,339-game original upstream fixture additionally
passed native body rewrite and identical external export; its full
original-text independent comparison is not claimed.
Aggregate evidence: evidence/47940133624.

## Native reconstruction extension

A separate diagnostic rebuild reconstructs all 47-byte index rows from
decoded native fields, recomputes name frequencies and front-coded name
tables while preserving byte-exact native name IDs/values, and encodes
every game body anew. It preserves the source database header and
source-derived search summaries. It is still NOT a general logical
writer: summary computation from authored moves, metadata mapping,
source-independent interning, collision/crash handling and full feature
coverage remain open. 8,192 generated row encoder/decoder comparisons
pass, and the local 1,339-record rebuilt database has identical
native manifests. The official external gate now independently checks
the rebuilt triplet as well.

## Completed independent full-triplet reconstruction gate

Run 47940615235 at f0c6c2c passed all 3,344 records, including
independently generated SCID4 input and the original upstream native
database. The newly generated index rows and namebase were accepted
by official SCID, with exact native manifests and identical official
PGN exports. All six hosted OS/architecture native runtime jobs passed
(run 47940615768). Shared metadata projection and strict Rust lint
passed too. Evidence: evidence/47940615235.

The following extension adds 1,000 independently generated legal
annotation trees with deterministic seed 20261208, two siblings and
nested branches, distinct initial and move comments, multiple NAGs,
clock/evaluation/arrow/square markers and non-ASCII text. It checks
against both the original independently generated PGN and official
SCID's export, as well as independently reading the rebuilt triplet.
This is a new qualification tier, not yet a completed result at this
checkpoint. It tests preservation, not semantic marker evaluation.

## Fresh logical creation candidate
Native SI4 creation now consumes a streaming iterator of ChessDB
PlayableRecord (owned or borrowed). It derives index rows, namebase,
moves2 opcodes, variation and comment markers, home-pawn and material
summaries, mainline promotion flags and counts. No source index or PGN
is needed by the production codec. Stored-line code is conservatively 0.
The writer uses bounded per-game scratch, 128 KiB game-file block
placement, strict format limits, staged and synced companions and
destination no-clobber installation. It is not an existing-database
mutation or a crash-atomic three-file transaction. Installation currently
requires a filesystem supporting hard links. Ordinary failure cleans
owned output; abrupt interruption may leave staging or partial destination.

Strict rejection currently covers unsupported record kinds/variants,
unrepresentable score/metadata, multiple comments at one attachment,
non-branch before-move comments, malformed or over-limit names/tags,
rating multiplicity, non-SCID ECO subdivisions and provenance. No implicit
loss approval or public write capability is advertised.

Independent qualification uses Python-chess in hosted CI to create
test-only canonical ChessDB records from source PGN; ScidVault creates
its own triple with no native source rows. Official SCID opens and exports
that triple. The gate compares original trees, independently re-opened
trees, headers, derived native summaries and block boundaries against
official SCID. A failed comparison must be investigated; no acceptance
until evidence is inspected.

## Scoped ChessDB driver candidate
Internal Database/Session now implement ReadDatabase, ReadSession,
HeaderReader, LifecycleRead, QueryPages and QueryWitnesses with a
handle-local snapshot namespace. Reopening invalidates old cursors;
the source is immutable by contract, not transactional. Native
count-free ordered pages use bounded output and lazy body reads;
preparing CSR postings is explicit and budgeted. Owned record projection
uses canonical moves2, Board96 starts, typed rating/event date/count
facts and native index provenance. Header-only and search paths do not
materialize owned games. The local end-to-end test exercises fresh
creation, reopen, read, deleted records, header order/duplicates,
variation witnesses, postings parity, cursor continuation and cancellation.

First independent logical creation run 47954043691 passed all five
authored source move trees and independent reopen. Exact index comparison
found the official writer's alternate absent-event-date encoding for
game year zero. Emit the same relative-zero-year encoding for years
0..3; do not relax the raw-summary comparator. Requalification pending.
Historical undecodable UTF-8, unknown extra tags, initial NAGs and empty
variations currently fail strict owned projection; no complete SCID3/4
read capability is advertised yet. Explicit loss approval and interoperable
source-provenance handling remain necessary for logical conversion.

## Scoped stream and opening explorer

The experimental session now exposes sequential owned record streaming,
independent exact search counts, and opening rows/count/statistics as
separate operations. Opening uses the first exact mainline occurrence
(including terminal positions) and the ChessDB aggregate primitives; ID
pages do not aggregate. Metadata-only opening selection is deliberate.
Ranked ordering beyond IDs is not yet supported. The new driver diagnostic
checks full owned logical trees and three opening targets independently
against python-chess. No public format capability is declared yet.

Run 47954954642: six-platform runtime counterpart 47954954786 passed.
The authored and generated 1,000-game logical writer cases passed exact
normalized trees, independent reopen and native index/header comparison.
The overall hosted run failed on a nonnumeric input PGN rating in the
held-out test-only adapter. Unknown rating markers '?' and '-' are now
mapped explicitly to missing in that adapter; other malformed ratings
still fail. Requalification is required. Evidence from the failed run is
retained without claiming the complete run passed.

## Explicit conversion loss accounting

Strict creation remains the default. A matching modulo-1024 reported-ply
fact is representable without loss. Changed count precision/value and
original opaque source provenance have separate explicit opt-in policies;
the successful export receipt reports the number of records affected by
each. Source-evidence approval never permits erasing undecodable semantic
text. All other unsupported facts remain hard failures. No durable
mutation contract is advertised. Local native read -> logical export ->
reopen checks complete game and additional metadata equality, with only
the approved original source provenance replaced by destination evidence.
