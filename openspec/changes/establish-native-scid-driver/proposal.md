## Why
Brett independently implements native SCID3/4 reading and SCID4 writing under MIT. ForcePly needs a reusable native ChessDB driver, not an application-specific abstraction.

## What Changes
- Audit and reuse as much verified permissive code as practical, prominently retaining authorship and notices.
- Implement native SCID3/4 reads, SCID4 new-database export, typed native record streaming, metadata and native query acceleration, explicit capability and fidelity reports, CLI and documentation.
- Defer both SCID5 capabilities to later independent milestones; retain isolated research.
- Qualify interoperability, correctness, performance and downstream use; no source mutation or unsupported claims.

## Capabilities
### New Capabilities
- `native-scid-driver`: qualified direct format access, query, export and provenance.

### Modified Capabilities
None.

## Impact
Standalone MIT library and CLI; coordinate ChessDB, GigaChess, PlyBridge and BlindBase. No GUI, existing-database mutation, automatic release or incompatible code imports.

## Mandatory acceptance scope
Complete SCID3 and SCID4 read and complete SCID4 creation/export are required. SCID5 read and write are explicitly out of scope for v0.1.0 by owner decision; each requires a subsequent whole-capability proposal. No partial generation may be exposed, even behind flags. Existing database mutation remains out of scope.

The driver shall ship with operational, reproducible CI, lawful versioned corpora, independent cross-reader/writer conformance, a permanent pinned Brett performance baseline, shared ForcePly workloads, paired regression gates, local private-corpus qualification and maintained public evidence. These are release and independent-review prerequisites, not optional follow-up work. No unchecked tasks may be represented as qualified.
