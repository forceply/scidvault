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
