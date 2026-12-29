## ADDED Requirements

### Requirement: Exact mainline ply query
ScidVault SHALL support ChessDB `NumberField::MainlinePlies` as a body-derived predicate for active SI3, SI4 and SI5 games, independently of the modulo-1024 `ReportedCount` index fact.

#### Scenario: Length exceeds index range
- **WHEN** a decoded mainline has 1024 plies and the index reports zero
- **THEN** exact count equals 1024 and a lower bound of one includes the game

#### Scenario: Short-circuited exact leaf
- **WHEN** an earlier Boolean term decides membership without evaluating exact count or any other body fact
- **THEN** no game body is required and unavailable unrelated bodies do not affect membership

#### Scenario: Reached malformed body
- **WHEN** an exact-count predicate reaches an invalid or truncated move stream
- **THEN** return the typed error rather than treating the count as zero or missing

### Requirement: Exact opening selection
ScidVault SHALL support exact mainline ply metadata selection with opening count, rows, statistics and prepared explorer, preserving first-occurrence semantics and checking the full suffix for an exact-count leaf.

#### Scenario: Nonempty opening selection
- **WHEN** opening selection requests MainlinePlies >= 1
- **THEN** empty games are excluded and nonempty games are included only if the requested opening position actually occurs

#### Scenario: Snapshot and cancellation
- **WHEN** a prepared selection is used with a different snapshot or a reached operation is cancelled
- **THEN** reject with the appropriate error without exposing a partial successful result
