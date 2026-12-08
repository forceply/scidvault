# v0.2.0 — Complete native SCID5 reading

## Why

ScidVault v0.1 establishes the SCID3/4 native foundation. SCID5 removes
important older-format capacity restrictions and carries explicit Chess960
and independent event-date information. Complete read support lets the
ForcePly applications consume modern collections through the same ChessDB
contract, without an intermediate PGN or SI4 database.

The engineering objective is to perfect existing solutions before
undertaking new format discovery. The preliminary audit found authoritative
file-level MIT SCID5 and ByteBuffer code, an independent MIT Rust reader
in Coxswain, existing Brett-derived SI3/4 foundations and our own isolated
SI5 codec. The change turns this evidence into a staged implementation
and qualification program; it does not assume that any reader is already
complete, equally performant, or safe to import wholesale.

## What changes

- Establish a living functionality-by-functionality reuse inventory,
  with permissive implementation/test admission, exact provenance and
  a decision for each candidate (adopt, adapt, already covered, oracle,
  seek permission, or defer). Prefer the easiest qualified work first.
- Complete the SI5 physical reader: headerless index, typed append-only
  namebase, database-info history, checked high-offset record access,
  native variant, tags, moves and annotations.
- Make SI5 a full read-capable member of the accepted ChessDB/GigaChess
  family: metadata, logical records, lifecycle, native search, ordered
  pages/counts, occurrences, opening explorer and qualified acceleration.
- Expose the same supported read interface and CLI as SI3/4, with precise
  format capabilities, native provenance and strict conversion FROM SI5.
- Reuse and extend the v0.1 qualification infrastructure. Independent
  correctness, resource, platform and paired regression evidence are
  mandatory; existing SI3/4 semantics and performance must not degrade.

## Scope and non-goals

In scope: SI5 read only, standard chess and Chess960, standard and custom
starts, all qualified logical/query operations, source-preserving read-only
interop, native conversion to representable existing target formats.
SI5 fresh creation, existing database changes, compaction, new storage
engines, additional chess variants, broad new indexing research and
unnecessary compatibility layers are out of scope.

A known essential gap without a qualified permissive solution blocks
release of the complete capability; it does not justify publishing a
partial reader. Seek upstream cooperation and permission before clean-room
work. Original difficult format investigations require separate owner
approval. This does not prohibit ordinary bug fixing, adaptation, tests
or performance work on known formats.

## Capabilities

- New: scid5-read
- Preserved: native-scid-driver (existing v0.1 requirements remain
  authoritative; reconcile the delta with the archived accepted baseline
  before merging, do not weaken whole-generation acceptance).

## Impact and sequencing

The existing branch openspec/add-scid5-read-support and separate worktree
/home/debian/projects/scidvault-v02 are authoritative for preliminary work.
Base 7fddfa3; preliminary source audit 740ea43. Do not edit, merge or
release the v0.1 branch from this assignment. Recover the accepted v0.1
and official dependency pins before the shared-contract integration
stage; isolated licensed-source review and physical tests may proceed now.
Do not duplicate the pending ChessDB migration or publish an unofficial
dependency graph. Final public v0.2.0 requires the completed v0.1 baseline,
strict OpenSpec validation, all applicable hosted gates, independent
review and explicit owner acceptance.
