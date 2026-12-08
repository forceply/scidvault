# Add complete native SCID5 read support (v0.2.0, WIP)

## Why
SCID5 is the natural next generation after qualified SI3/SI4 read and
SI4 fresh creation. It lifts physical database limits and introduces
explicit Chess960 and independent event-date fields. A complete native
read driver unlocks existing SCID5 collections for PlyBridge, BlindBase
and the ForcePly ecosystem without an intermediate PGN representation.

## What Changes
- Audit and prioritize verified permissively licensed implementations,
  tests and upstream contributions; retain exact provenance and notices.
- Promote the existing isolated SI5 codec only after independent
  validation; reuse the existing native body decoder, GigaChess,
  typed ChessDB semantics, source/session and acceleration infrastructure.
- Qualify complete header, annotated logical record, query, opening,
  lifecycle, variant and bounded file-backed read behavior for SI5.
- Keep SI3/4 behavior and performance intact. No public partial SI5
  capability until acceptance.
- Defer SI5 writing, mutation, compaction and expensive original format
  research. Unknown functionality remains explicitly unsupported; no
  requirement to invent reverse-engineered support for this milestone.

## Impact
- Active v0.1.0 release branch remains independent and unchanged.
- New format-specific internals and shared native primitives; one
  final public ChessDB driver contract, not a separate chess engine.
- Final implementation integration follows the official ChessDB release;
  isolated research, permissive-source review and independent physical
  qualification can proceed now.
