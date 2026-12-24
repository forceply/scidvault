## ADDED Requirements

### Requirement: Adopt published ForcePly 0.5/0.6 foundations cleanly
The ScidVault 0.3.0 candidate SHALL depend on exact published crates.io versions `gigachess =0.6.0`, `chessdb =0.5.0`, `chessdb-exec =0.5.0`, and `chessdb-conformance =0.5.0` with verified archive checksums, pure-Rust permissive dependencies, single nominal `Board96` and `ChessDB` type identity, and Rust 1.88 MSRV compatibility.

#### Scenario: Dependency-only baseline verification
- **WHEN** the dependency-only candidate is built and checked with Rust 1.88 and stable toolchains
- **THEN** `cargo tree --locked` SHALL contain exactly one version each of `gigachess` (`0.6.0`) and `chessdb` (`0.5.0`), every crate checksum SHALL match crates.io, and all unit, integration, conformance, and SI4 export tests SHALL pass before native optimization begins.

### Requirement: Preserve full correctness, fidelity, and direct native access during optimization
Every retained research recovery or native SI5 traversal optimization SHALL preserve direct native file access, source immutability, full move/variation/annotation validation, custom FEN and Chess960 legality, malformed-input rejection, deterministic cancellation, bounded memory, and complete ordered ID, page/resume, witness, and continuation equivalence.

#### Scenario: Selective optimization admission
- **WHEN** an isolated research patch or new native optimization is evaluated on top of the dependency-only candidate
- **THEN** it SHALL be retained only if independently verified semantic tests pass identically and same-runner paired benchmarks show net benefit without unexplained adverse controls; otherwise it SHALL be withdrawn and its disposition recorded.

### Requirement: Qualify comparative performance and capacity honestly
Final performance and capacity claims for ScidVault 0.3.0 SHALL come from executed same-runner paired runs on the exact final candidate across representative corpora (25K, 100K, 1M, rich) and targeted 5M/10M capacity gates, separating published `v0.2.0`, dependency-only, final optimized candidate, and official SCID diagnostics without conflating unequal validation scopes.

#### Scenario: Residual gap against official SCID
- **WHEN** a measured cell remains slower than official SCID without weakening validation or violating clean-room rules
- **THEN** the release dossier SHALL report the exact residual gap, measured causes, attempted alternatives, and recommended 0.4.0 follow-up rather than weakening contracts or blocking a qualified 0.3.0 candidate.

### Requirement: Reusable tag-triggered release engineering and handoff
The release candidate SHALL provide verified 0.3.0 packaging, reconciled historical OpenSpec statuses, accurate current-version documentation, downstream PlyBridge and BlindBase compatibility checks without modifying their production branches, and a version-validated tag-triggered publishing workflow that never publishes on ordinary pushes or pull requests.

#### Scenario: Tag-triggered publication preflight
- **WHEN** a version tag `vX.Y.Z` is pushed or manually retried after owner approval
- **THEN** the release workflow SHALL verify that tag version matches `Cargo.toml`, source is on `main`, prepublication checks and exact archive reproduction pass, and already-published retries are handled safely without corrupting registry state.
