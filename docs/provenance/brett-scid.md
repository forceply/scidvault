# Brett SCID codec provenance (initial adaptation)

Upstream https://github.com/Lakis01/Brett, pin
61cf21fa7f9a05f7031df5287e20b04741d9a7be. Copyright (c) 2026 Markus
Hinterreiter; preserve original MIT grant in BRETT-LICENSE.
Source recovered from the independent research checkout.
Original src/scid.rs: decode_entry/decode_event_date/big-endian helpers
adapted directly; namebase front coding, standard/custom piece ordering,
piece relocation/capture and opcode geometry adapted to borrowed byte
views, checked bounds and GigaChess. No cozy-chess, UI, artwork, data
assets, GPL implementation or third-party database imported.
Move-event facts and move validation now use GigaChess 0.4.1.
Index raw slices and compact name arenas, typed errors and physical
streaming events are new implementation work. Native writer opcode geometry and namebase/index encoding facts are now
adapted from src/scid/writer.rs; no upstream UI, game model or accelerator
imported. Writer blob verified: 18a817c55515ca1ccf6e8e0556f03affc7d228d0.
The writer is independently structured around borrowed native bytes and
GigaChess move events. Upstream declares independent format
implementation; full file-history and transitive provenance verification
remain required before qualification or publication.

Recovered source identity was verified by comparing local Git blob hashes
with GitHub's contents API at the exact pinned revision:
src/scid.rs 54f69e51310b4abd9e37ee2638aaae74f94c81f4;
LICENSE 27ac19cdf451565033bb48833f09e3406efe683b.
