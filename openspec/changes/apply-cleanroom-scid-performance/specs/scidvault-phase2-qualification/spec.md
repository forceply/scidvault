## ADDED Requirements

### Requirement: Preserve the accepted production contract
The Phase 2 implementation SHALL retain frozen Phase 1 behavior, correctness, read-only SI5 scope, legacy compatibility, native Board96/moves2 execution and exact ChessDB query semantics. It SHALL NOT weaken validation, cancellation, resource bounds or accepted performance.

#### Scenario: Experimental replay change
- **WHEN** a candidate changes native traversal or owned materialization
- **THEN** independently authored and previously qualified fixtures SHALL retain exact results, witnesses, metadata, annotations and error behavior, and unsupported capabilities SHALL remain explicit.

### Requirement: Qualify independent performance experiments
The implementation SHALL admit an optimization only after independently rebuilt unchanged controls and same-runner candidate comparisons establish an equivalent-workload benefit without unexplained regressions. Comparator operations with different validation or materialization SHALL be labeled diagnostic.

#### Scenario: Unfavorable or inconclusive measurements
- **WHEN** a candidate shows a reproducible regression or an unsupported performance claim
- **THEN** its evidence SHALL be retained and the candidate SHALL remain isolated or be rejected.

### Requirement: Preserve provenance and release boundaries
The project SHALL maintain an attributable disposition for every approved opportunity and an auditable record of source, fixtures, revisions and hosted evidence. Restricted research and unapproved external implementation materials SHALL NOT be accessed or adopted. No merge or release SHALL occur without explicit authorization.

#### Scenario: Qualification checkpoint
- **WHEN** a Phase 2 experiment is proposed for integration
- **THEN** its exact source identity, independent correctness results, matched performance results, retained resources, provenance and outstanding limitations SHALL be available for independent review.
