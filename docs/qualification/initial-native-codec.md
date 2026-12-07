# Initial native physical codec checkpoint

Internal development only. Not a complete SCID reader or a supported public API.
No release is permitted. Cargo publish=false.

## Research recovery
Owner supplied independent SCID report; original checkout recovered at
/home/debian/scid-research.Ytmecc. Brett and official SCID source pins verified.
The report's F01–F15 remain acceptance inputs. Latest discovered ChessDB
review candidate d8356e97cf481a4a8f5bc9fd323f6d613b6856e6 (0.2.1 development)
has orthogonal lifecycle, snapshot identity lifetime, optional count-free
browsing, portable borrowed headers and separate explorer profiles.
These findings were verified by inspecting source; the coordinated candidate
is not yet adopted or qualified in ScidVault. No new competing public API.

## Implementation
- GigaChess 0.4.1 only, native Board (96 bytes) and Move (2 bytes).
- Borrowed fixed-width SI3/SI4 index entries; no eager logical headers.
- Raw name bytes in compact arenas with checked IDs and prefix ranges.
- Native opcode translation with direct moves2 and shared MoveEvent facts,
  followed by GigaChess legal play. No full legal-move list search, PGN or SAN.
- Borrowed pre/post logical boundaries; transient board view for consumers,
  no consumer-side mandatory second replay.
- Inline SCID piece identity arrays and reusable variation stack; mainline
  test verifies zero stack allocation. Actual allocation volume/latency
  are not measured. Parent-state copying and name arena layout require
  paired profiling before optimizing.
- Raw tags, NAGs, comment markers and trailing comment bytes retained.
  Logical annotation association, complete native field inventory, character
  decoding policy and fidelity receipts remain incomplete.

## Local executed evidence
Rust debug and release tests: 9 passed, 1 explicitly ignored external fixture.
Strict Clippy, fmt and OpenSpec passed.
The ignored local fixture was then explicitly executed against the official
SCID source checkout (4a0d935680980ef135db089d7292bac18f76b1ca), gtest/res_database
triple: version 400, 1339 records, 108805 decoded moves, 30 variation starts,
0 empty records, 0 scan errors. No data copied into repository or uploaded.
Fixture SHA-256:
- si4 df902490a4591e05317e4c496518501c0ec5b15a45db711d53815c4afa4c55c1
- sn4 d9af949ff0b0b46224ba82da941ce1cd4f14fb5e33718088f281cfcd8c116f19
- sg4 1f57b7122309d3c9a65b557032757a50a90f892173649c1fdd67cd677a6fe0bd

Reproduce on authorized fixture:
SCIDVAULT_LOCAL_FIXTURE=/path/to/res_database.si4 cargo test --locked scan_native_fixture -- --ignored --nocapture

This establishes successful physical decoding with legal replay on an
independently supplied SCID4 file family, not independent per-move/metadata
parity or full logical coverage. The fixture diagnostic loads the small
files into memory, not a production file-backed session. No private data
should be used in public CI. No qualified SCID3 real corpus, SCID5, native
writer, ChessDB session or search, Brett comparison or release evidence yet.
