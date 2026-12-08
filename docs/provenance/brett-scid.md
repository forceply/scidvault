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

## File-history review (2026-12-08)

Fetched the complete commit history reachable from the pinned revision
using a blob-filtered clone (not a shallow checkout). Both selected
implementation paths have 17 distinct touching commits combined, all
attributed to Markus Hinterreiter. Reader added in
ca4064f97b199aec20f4d81d653e1448adb26e2a (2026-10-22), writer in
c956546f1905a71605dd4b5a41af15f07cfb7dad (2026-10-27), repository
license present from initial 12a292711c690081ed5391c23f1ec9016be50ff6.
The upstream reader and writer at the pin explicitly describe independent
format implementations; THIRD_PARTY_NOTICES.md confirms format-reference
only, no copied/linked SCID implementation. The earlier Brett application
did use GPL chess/PGN dependencies; migration d316d5cc04ba254de5729035440c69f319198537
and removal fecdde172325db9c07168b0bdeb0b2bab49ad4c4 occurred on
2026-10-29 before our pin. ScidVault uses neither those dependencies nor
Brett's chess/domain models. The selected adaptation starts in 6d0f982
(reader), a172118/f0c6c2c (native physical reconstruction), 2a1e2da
(logical writer). Core move semantics and data structures are GigaChess
and ScidVault implementations, not Brett's application.
No upstream artwork, fonts, reference databases or photo packs are
redistributed. This establishes the recorded history and upstream
license declarations, not a legal guarantee of all underlying IP;
independent review remains appropriate before publication.
