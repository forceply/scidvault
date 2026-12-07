## Provenance
Pin Brett 61cf21fa7f9a05f7031df5287e20b04741d9a7be, audit license/history of reader, writer, accelerator, tests and examples. Preserve original authorship, notices and source-to-target mapping; adapt rather than reinvent. Replace Brett UI/domain and cozy-chess with qualified ChessDB and GigaChess. scidtopgn current GPL-3.0-or-later is an external oracle only; search for other permissive revisions or libraries. No restricted corpus/ICCF assets.

## Architecture
Coordinate actual qualified ChessDB revision with active API/SCID agents. Static dispatch, borrowed/native typed records, Board96/moves2, explicit capabilities, typed errors, stable IDs, cursors, snapshot semantics, bounded streaming, no duplicate record model or text intermediate. Separate codec only if justified. Cover headers, extra tags, variations, comments, NAGs, clocks, flags, custom starts, null moves, castling, promotions, EP and explicit unsupported variants.

## Read and export
Read SI3/SN3/SG3 and SI4/SN4/SG4, validate offsets, names, IDs, metadata and deleted flags; lazy header/game loading; malformed records explicitly reported. New SI4 family export only, strict fidelity default; expose format limits including record size/count, file size, names/tags/rating bounds and encoding. Never silently truncate. Stage, verify by independent reopen, preserve sources and existing destinations, report cancellation/cleanup. Multi-file renames are not atomic: independently test interruption, durability, disk-full and collision. SCID5 needs lawful version-specific evidence. In-place edits/delete/compact deferred.

## Search and performance
Evaluate Brett CSR postings, native SCID material/home-pawn signatures, numeric metadata and streaming scans. Implement qualified shared query semantics, fail closed on unsupported operations, no false-negative pruning, exact witnesses, branch-local and inclusive-window semantics. Compare release builds against Brett and independent tools on matched 25k/100k/1M and lawful larger inputs; report cold/warm median/p95, allocations, RSS, footprint, throughput, replay and selectivity, same workers, exact results. Bounded disk and hosted CI.

## Qualification
Real SI3/4 fixtures and original synthetic cases; separate SCID/SCID vs PC and scidtopgn executable oracles, no self-roundtrip-only acceptance. Validate names/dates/rounds, annotations/variations, offsets, unsupported features, corruption, failures, cancellation, parallel determinism. Linux/macOS/Windows x64 and ARM64 where available; disclose untested targets. Independent review and downstream handoff before owner-authorized release.
