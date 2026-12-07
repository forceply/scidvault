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
