## ADDED Requirements

### Requirement: Native record contract
ScidVault SHALL expose qualified SCID records through ChessDB and GigaChess without a mandatory intermediate PGN representation.

#### Scenario: Supported SCID source
- **WHEN** a qualified source is opened
- **THEN** report actual version, capabilities and native records without modifying the source.

#### Scenario: Unsupported request
- **WHEN** a generation, predicate or record kind is unsupported
- **THEN** report the precise unsupported capability before execution.

### Requirement: Safe verified export
ScidVault SHALL verify staged new SCID4 output independently and require strict fidelity by default.

#### Scenario: Representational loss
- **WHEN** content cannot be represented
- **THEN** reject strict export or require explicit permission for enumerated loss and return a receipt.

#### Scenario: Failed conversion
- **WHEN** writing, cancellation or verification fails
- **THEN** preserve source and existing destinations and report failure or owned staging recovery.

### Requirement: Independent qualification and attribution
ScidVault SHALL preserve original authorship and notices and require independent correctness and performance evidence.

#### Scenario: Permissive module is reused
- **WHEN** a verified module is adapted
- **THEN** record original authors, license, exact revision and modifications and preserve notices.

### Requirement: Whole-generation support
ScidVault SHALL qualify complete read and write capabilities independently per format generation and operation scope. Unsupported or incomplete generations SHALL NOT be exposed as production capabilities.

#### Scenario: SCID5 remains incomplete
- **WHEN** complete version-specific coverage or independent qualification is absent
- **THEN** reject that capability explicitly, isolate research, and record a subsequent milestone rather than exposing partial support.

### Requirement: Operational qualification infrastructure
ScidVault SHALL reuse qualified ForcePly development infrastructure where practical and maintain separate correctness, conformance, differential, fuzz, native platform, benchmark, regression, interchange, packaging and release-candidate workflows alongside strict OpenSpec and Rust checks.

#### Scenario: Candidate readiness
- **WHEN** an implementation is proposed for external review
- **THEN** require executed workflow results, exact revisions and run links, actual native execution evidence, and inspected machine-readable reports; skipped, placeholder or compile-only evidence SHALL NOT satisfy runtime gates.

### Requirement: Lawful reproducible corpora
ScidVault SHALL maintain versioned manifests of deterministic corpus tiers (1k, 25k, 100k, 1M, 5M and practical 10M+) with source, license, provenance, counts, selection and independent generation procedures and checksums.

#### Scenario: Redistribution not verified
- **WHEN** a database or fixture has ambiguous or restricted rights
- **THEN** exclude it from public CI, caches and artifacts and permit only authorized local read-only qualification.

### Requirement: Independent logical conformance
ScidVault SHALL compare complete logical records and cross-writer/reader interoperability against independent writers, SCID, SCID vs. PC, separate scidtopgn executable and authored expectations where applicable; Brett and derived code alone SHALL NOT establish independence.

#### Scenario: Oracle drops metadata
- **WHEN** an executable omits a format-specific field
- **THEN** use independent expected format behavior and report the omission, not silently accept loss.

### Requirement: Permanent comparable benchmarks
ScidVault SHALL maintain a pinned Brett baseline and shared ChessDB workload comparisons with PlyByte and CBVault, measuring equivalent semantic coverage and separating accelerator construction, steady-state, native conversion and PGN-mediated conversion.

#### Scenario: Non-equivalent workload
- **WHEN** a baseline does not support the operation or fidelity
- **THEN** report N/A and the reason rather than invent a speed comparison.

### Requirement: Performance regression gate
ScidVault SHALL use paired same-runner release measurements with identical relevant settings, worker counts and equivalent results, reporting cold/warm conditions, median, p95, dispersion and machine metadata.

#### Scenario: Credible regression
- **WHEN** a regression exceeds established measured variability and is confirmed
- **THEN** block acceptance unless the owner explicitly approves the specific regression; rerun inconclusive results.

### Requirement: Private local qualification and public evidence
ScidVault SHALL provide a pinned reproducible local qualification entry point, read-only external corpus configuration, fingerprints, expected manifests, structured reports, sanitized evidence and independent application interoperability instructions. It SHALL maintain public reproduction documentation, manifests, matrices, pinned revisions, measurement history and CI links.

#### Scenario: Private collection qualification
- **WHEN** restricted or private data is tested locally
- **THEN** preserve original sources and keep identifying content and files out of public logs and evidence; share only sanitized aggregate evidence.
