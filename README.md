# ScidVault

Native SCID database interoperability for Rust and the ChessDB ecosystem, maintained by ForcePly.

**Status: implementation and qualification — no published driver package yet.**

The planned first release is 0.1.0. Native SCID v3/v4 development and SI4
qualification are in progress on development branches; v5 read support is a
separate 0.2.0 milestone. The public default branch is the project landing
page, not a published driver implementation. Do not infer support for every
format or writing operation from the roadmap. Final release receipts will
define exact format, feature, correctness and performance coverage.

## Acknowledgments

We gratefully acknowledge [Brett](https://github.com/Lakis01/Brett), by Markus Hinterreiter and contributors, for its independent MIT-licensed SCID implementation. ScidVault development adapts verified permissively licensed work, preserve original authorship and notices, and record what we adapted. We do not claim their implementation as our own. See THIRD_PARTY_NOTICES.md and docs/provenance.md.

Independent of Brett, SCID, SCID vs. PC and BlindBase; no endorsement implied. Intended to serve any application through ChessDB and GigaChess. See docs/roadmap.md and openspec/changes/establish-native-scid-driver/proposal.md. MIT license; third-party notices remain applicable.

## ForcePly ecosystem

[ForcePly](https://github.com/forceply) develops interoperable chess infrastructure:
[GigaChess Rust](https://github.com/itshak/gigachess-rs) and
[TypeScript](https://github.com/itshak/gigachess) provide chess rules and compact board representations;
[ChessDB](https://github.com/forceply/chessdb) defines shared database contracts;
[CBVault](https://github.com/itshak/cbvault), [PlyByte](https://github.com/forceply/plybyte)
and [ScidVault](https://github.com/forceply/scidvault) provide native database implementations
at their respective published or development stages.
[PlyBridge](https://github.com/itshak/plybridge) is a conversion application in development.
Each project has independent release and qualification criteria.
