## ADDED Requirements

### Requirement: Permissive-first implementation admission
The project SHALL prioritize verified permissively licensed code and tests, retain exact source provenance and notices, and defer new original research unless separately approved.

#### Scenario: Reusable existing implementation
- **WHEN** an existing component meets license and provenance requirements
- **THEN** evaluate equivalent semantics, resources and performance before adopting it, and preserve its attribution.

#### Scenario: Nonpermissive or uncertain source
- **WHEN** license clearance is absent
- **THEN** do not import its implementation; use lawful independent oracle tests or seek clearance, with any clean-room work separately approved.

### Requirement: Complete native SCID5 read capability
ScidVault SHALL qualify SCID5 read independently of write and SHALL retain direct canonical native record and query semantics without a PGN or SI4 intermediary.

#### Scenario: Qualified SCID5 source
- **WHEN** complete read qualification and official ChessDB integration are accepted
- **THEN** provide typed native metadata, logical records including Chess960 and variations, lifecycle and supported native queries through the common driver.

#### Scenario: Incomplete generation support
- **WHEN** essential read coverage or qualification is missing
- **THEN** keep SCID5 unsupported in the public driver and record the blocked work.

### Requirement: Bounded high-offset access
Native SCID5 reads SHALL preserve 64-bit location arithmetic, checked body and name ranges, bounded memory and immutable-by-contract source semantics.

#### Scenario: Record located beyond 4 GiB
- **WHEN** a valid SI5 row locates a body above the SI4 offset range
- **THEN** return the actual native record using bounded file access without reading preceding game data.

### Requirement: Read-only scope and regression protection
The v0.2.0 change SHALL exclude SCID5 creation and mutation and preserve all accepted SI3/4 correctness and performance gates.

#### Scenario: Write request
- **WHEN** SCID5 creation or mutation is requested
- **THEN** report unsupported capability without modifying files.
