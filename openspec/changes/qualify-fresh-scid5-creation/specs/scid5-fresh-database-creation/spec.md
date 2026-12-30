## ADDED Requirements

### Requirement: Fresh native creation is distinctly scoped
A qualified SCID5 creator SHALL create a new native companion-file set from supported shared logical records without an SI4/PGN intermediary, mutation or replacement of any existing source database. It SHALL explicitly reject unsupported or unrepresentable content unless a qualified, owner-approved loss policy is selected.

#### Scenario: Existing destination or unsupported record
- **WHEN** the destination already exists or an input cannot be represented under the selected capability
- **THEN** creation fails with a typed result without altering existing database contents.

### Requirement: Complete durable publication
The creator SHALL stage and validate the complete companion set before publishing it at a new destination, using a documented independently qualified publication boundary. Faults, interrupted writes and cancellation SHALL NOT expose partial output as a successfully created database.

#### Scenario: Failure during staged creation
- **WHEN** creation fails before the qualified publication boundary
- **THEN** no incomplete output is admitted as a valid database and existing data remains unchanged; recovery behavior is documented and independently tested.

### Requirement: Independent interoperability and bounded qualification
Fresh creation SHALL remain unavailable until admitted layout facts, independent reader reopen, semantic and annotation parity, adversarial faults, resource ceilings and existing-reader regression gates are verified on supported platforms.

#### Scenario: Independent reader rejects output
- **WHEN** a qualified external reader disagrees on supported records or cannot reopen a staged output
- **THEN** the creation capability is not admitted and the evidence is recorded without claiming support.
