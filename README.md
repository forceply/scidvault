# ScidVault

Native SCID database interoperability for Rust and the ChessDB ecosystem, maintained by ForcePly.

**Status: implementation and qualification — no published package yet.**

The proposed 0.1.0 scope is native SCID3/4 reading and fresh SCID4
creation. Existing-database mutation, compaction and SCID5 are not
0.1.0 release promises. SCID5 read development belongs to 0.2.0.
The current source remains non-publishable until the exact published
ChessDB 0.3.0 and GigaChess 0.4.2 dependencies, native format scope and
cross-platform package gates are qualified.

See the [v0.1 pre-integration acceptance dossier](docs/qualification/v0.1-preintegration.md), [pre-release readiness](docs/qualification/pre-chessdb-release.md), [performance evidence](docs/qualification/cross-library-performance-ledger.md), and [private local qualification](docs/qualification/private-local.md).

## Acknowledgments

We gratefully acknowledge [Brett](https://github.com/Lakis01/Brett), by Markus Hinterreiter and contributors, for its independent MIT-licensed SCID implementation. ScidVault adapts selected permissively licensed native format code, preserves original authorship and notices, and records its source history and modifications. We do not claim their implementation as our own. See THIRD_PARTY_NOTICES.md and docs/provenance.md.

Independent of Brett, SCID, SCID vs. PC and BlindBase; no endorsement implied. Intended to serve any application through ChessDB and GigaChess. See docs/roadmap.md and openspec/changes/establish-native-scid-driver/proposal.md. MIT license; third-party notices remain applicable.
