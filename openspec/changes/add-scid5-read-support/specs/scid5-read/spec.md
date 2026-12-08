## ADDED Requirements

### Requirement: Permissive-first implementation admission
ScidVault SHALL prioritize qualified existing permissive implementations, preserve file-level provenance and attribution, and document reuse decisions before undertaking new difficult format research.

#### Scenario: Existing candidate covers a required function
- **WHEN** a required function has an existing permissively licensed implementation
- **THEN** record its exact revision, source paths, license, authorship, history, dependencies, correctness, resource and performance evidence, and adopt or adapt it if it improves the qualified native implementation.

#### Scenario: License or functionality gap
- **WHEN** only an unclear or incompatible license or an incomplete implementation is available
- **THEN** seek a permissive grant or upstream solution, use separate lawful executable oracles where applicable, and defer independently authored clean-room or difficult original research until separately authorized.

#### Scenario: Essential unresolved gap
- **WHEN** no qualified solution exists for an essential read capability
- **THEN** record the blocker and keep the complete SCID5 capability unreleased rather than silently reducing its scope.

### Requirement: Complete native generation and lifecycle contract
ScidVault SHALL expose SCID5 through the accepted common ChessDB read interface, using direct GigaChess native decoding with source-local identities and explicit capabilities.

#### Scenario: Valid source
- **WHEN** a qualified SI5 index and its SN5 and SG5 companions are opened
- **THEN** report the native generation and available read operations, expose all valid physical records and preserve source-local IDs without a PGN or SI4 intermediary.

#### Scenario: Marked-deleted row
- **WHEN** a record is marked deleted but remains physically present
- **THEN** ordinary queries exclude it, explicit catalogue and selected-record operations retain its identity and lifecycle, and other IDs are not renumbered.

#### Scenario: Unqualified operation
- **WHEN** a format, variant, query predicate, lifecycle operation or write request is unsupported
- **THEN** report the precise unsupported capability before executing it and do not alter source members.

### Requirement: Physical metadata fidelity and typed namebase
ScidVault SHALL validate and preserve all SCID5 index fields, native name identities and database-info history and expose their representable canonical facts.

#### Scenario: Native index row
- **WHEN** a valid 56-byte little-endian row is read
- **THEN** preserve its five IDs, variant bit, dates, rating types and values, result, ECO subdivision, flags, annotation ratings, reported plies, location, stored-line and material/home-pawn evidence without inheriting SI4 field-width restrictions.

#### Scenario: Interleaved database information
- **WHEN** typed name entries and database-info updates are interleaved
- **THEN** resolve native IDs according to their kind and sequence, preserve raw info history and expose the latest recognized values without shifting name IDs or silently dropping unknown information.

#### Scenario: Invalid native data
- **WHEN** an index has a partial row, an ID or body range is invalid, or a namebase entry is malformed or exceeds configured limits
- **THEN** return a precise corruption, unsupported or resource-limit error without fabricating or truncating records.

### Requirement: Bounded high-offset source access
ScidVault SHALL perform read-only bounded file access with checked 64-bit locations, explicit memory admission, cancellation and immutable-by-contract source identity.

#### Scenario: Offset beyond SI4 range
- **WHEN** a valid record is located beyond 4 GiB in SG5
- **THEN** read and decode that record through bounded positional/window access without allocating or reading the preceding game file.

#### Scenario: Source changes or resource exhaustion
- **WHEN** a source identity check detects a change or a configured resource budget is exhausted
- **THEN** fail explicitly, do not publish incomplete prepared state, and preserve all original companions.

#### Scenario: Cancelled request
- **WHEN** a read, scan or preparation is cancelled
- **THEN** terminate bounded work, join admitted workers, discard partial prepared state and permit a valid subsequent request.

### Requirement: Canonical metadata and text semantics
ScidVault SHALL preserve the authoritative typed metadata contract across borrowed native and owned logical representations.

#### Scenario: Rating domain
- **WHEN** a supported rating is absent, a category is unsupported, or a stored rating is malformed
- **THEN** distinguish Missing, Unsupported and Undecodable using the official ChessDB semantics without duplicate authorities.

#### Scenario: Native summary is approximate
- **WHEN** reported plies or annotation ratings do not encode an exact logical count
- **THEN** preserve the native evidence and separately derive exact logical counts when requested.

#### Scenario: Text and date facts
- **WHEN** the source contains independent dates, non-Elo ratings, extended ECO, legacy or undecodable text, or unknown native tags
- **THEN** preserve representable facts and raw evidence with an explicit encoding and loss policy; do not silently guess, clamp, normalize or replace.

### Requirement: Complete annotated native replay
ScidVault SHALL decode standard chess and Chess960 natively using the common GigaChess representation and preserve qualified annotation and variation semantics.

#### Scenario: Chess960 castling
- **WHEN** an independently verified Chess960 record contains legal castling, including stationary or overlapping origin/destination geometries
- **THEN** preserve variant and canonical castling identity, replay subsequent moves correctly and keep branch-local piece state consistent.

#### Scenario: Conflicting variant declarations
- **WHEN** index variant, FEN or explicit tags conflict
- **THEN** apply verified producer rules or return an explicit error, never silently reinterpret the game as standard chess.

#### Scenario: Annotation and branch traversal
- **WHEN** a record contains initial, mainline or variation annotations, nested/sibling variations, promotions, en passant or null moves
- **THEN** preserve complete native move and attachment semantics, including the initial and terminal positions; unsupported valid structures are explicit release blockers, not dropped content.

### Requirement: Shared native query parity
ScidVault SHALL preserve the applicable accepted v0.1 read/query semantics for SCID5 without mandatory record materialization or an intermediate text representation.

#### Scenario: Query execution
- **WHEN** a supported metadata, exact position, material, fragment, role/pawn, annotation, Boolean or temporal predicate is executed
- **THEN** return canonical matching IDs and witnesses with the same window, persistence, numbering, variation and variant semantics as the reference contract.

#### Scenario: Pagination and opening statistics
- **WHEN** a caller requests count-free pages, ranked pages, exact counts, occurrences or opening rows/statistics
- **THEN** preserve stable snapshot-bound ordering and continuation identity, and execute separate counts and continuation-bearing operations without fabricating rows.

#### Scenario: Prepared native acceleration
- **WHEN** a native accelerator or summary proof is used
- **THEN** qualify exact parity with the unprepared reference path, restrict proofs to their verified domain, preserve deterministic errors and cancellation, and fall back safely on uncertified records.

### Requirement: Strict conversion from SCID5
ScidVault SHALL support canonical native conversion FROM SCID5 to qualified representable target drivers, independently of SCID5 writing.

#### Scenario: Representable target
- **WHEN** source logical records are representable by an accepted target
- **THEN** transfer directly through the common record contract and verify the resulting logical contents independently.

#### Scenario: Target cannot represent content
- **WHEN** variant, metadata, annotation, provenance or native limits cannot be represented by the target
- **THEN** reject strict conversion or require distinct explicit loss authorization and receipt for each affected loss category, preserving the original source.

### Requirement: Independent completeness and performance qualification
ScidVault SHALL execute and inspect all applicable correctness, conformance, fuzz, resource, runtime, interchange and comparative performance gates defined in the qualification plan, preserving accepted SI3/4 performance.

#### Scenario: Independent producer and corpus
- **WHEN** a candidate read capability is submitted for acceptance
- **THEN** require independent native producer and logical oracle results, authored and held-out cases, rich and Chess960 fixtures, lawful capacity tiers and six-platform native runtime evidence with exact pins and aggregate receipts.

#### Scenario: Inequivalent competitor
- **WHEN** a competitor lacks the operation, produces partial or lossy output, or differs in required semantics
- **THEN** retain the discrepancy and mark comparative speed N/A rather than rank unequal operations.

#### Scenario: Credible regression
- **WHEN** same-runner independent A/A2/B controls establish a reproducible regression in an accepted SI3/4 or SI5 workload
- **THEN** remediate it and repeat qualification; unresolved regressions block release unless the owner explicitly authorizes a specific exception.

#### Scenario: Private data
- **WHEN** a restricted corpus is qualified locally
- **THEN** use read-only pinned procedures and private receipts, share only authorized sanitized aggregate results, and never upload the corpus or identifying fingerprints automatically.

### Requirement: Read-only release and coordinated dependency gate
ScidVault SHALL keep SCID5 creation, mutation and compaction out of v0.2.0 and SHALL require the accepted v0.1.0 and official ChessDB baseline before public integration.

#### Scenario: Candidate release
- **WHEN** the implementation and all applicable gates are complete
- **THEN** verify the official registry-only dependency graph, one supported public API and CLI, documentation, downstream smoke tests, independent review and explicit owner acceptance before merge, archive or publication.
