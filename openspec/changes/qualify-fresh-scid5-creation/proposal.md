## Why
ScidVault 0.3.1 supports reading SCID5 and staged fresh SCID4 output. Fresh SCID5 creation is explicitly deferred, and claims that another reader can create it do not establish independent interoperability, representability or durability. A separately scoped qualification can add a useful native interchange capability without changing existing database files.

## What Changes
- Independently admit the SCID5 layout and a fresh-output capability contract.
- Evaluate fresh creation of a complete companion-file set at a new staged destination, using shared logical records and native chess semantics without an SI4 or PGN intermediary.
- Qualify representability, explicit loss/error behavior, independent reader interoperability, crash safety and scale before capability admission.

## Capabilities
### New Capabilities
- `scid5-fresh-database-creation`: Fresh staged native SCID5 output.

### Modified Capabilities
None until independently qualified implementation.

## Impact
No mutation, deletion, upgrade, replacement or compaction of existing databases, no private or restricted data in public CI, no release authorized. This proposal is separate from checked traversal and shared PGN emission work.
