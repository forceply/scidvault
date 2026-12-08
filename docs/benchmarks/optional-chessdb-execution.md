# Optional ChessDB evaluator qualification

Experimental adapter only. The active SCidVault driver branch is unchanged.
ChessDB f132cb617cac33aef87e8388e9cd93213d997b46 provides an optional
reference-execution feature. Both builds use identical native consumer
source, Rust 1.97.1, fat LTO, one codegen unit. The independent SCID4
upstream fixture has 1,339 records; fixture/namebase SHA-256 digests
are retained in the paired evidence. All 981 matches and result
checksums agree, with zero measured allocations and bytes.

16 tests pass in each feature configuration, one optional fixture
test is ignored; strict all-feature Clippy passes.

30 randomized A/A and A/B pairs, 1,000 scans per sample. A is the
reference-enabled dependency, B disables the evaluator. The native
probe itself invokes no generic evaluator in either arm.
- Decoded native scan: B/A -0.69%, CI -1.14..-0.14%.
- Raw specialized native scan: -0.12%, CI -0.30..+0.11%.
- Borrowed portable metadata view: +4.62%, CI +4.47..+4.99%.
- Both executables: 407,760 bytes; different SHA-256.
- Main function: same 7,033 bytes length and 1,447 normalized
  instructions. Symbol address is 0x10990 in A, 0x10a80 in B.
  Address relative to 64-byte boundaries changes from 16 to 0.
  Normalization removes symbol addresses and RIP-relative displacements;
  this is not proof of identical external callees or memory behavior.

The borrowed-view regression fails the performance gate. The optional
feature proves architectural independence, not a guaranteed speedup.
The raw native path is still fastest. Do not infer a required feature
default or adopt this experimental qualification dependency in production.

Reproduction: build native_feature_probe with and without --features
reference, using the same release LTO/codegen profile above; copy each
binary as reference/minimal to a temporary directory. Run
qualification/metadata/scripts/feature-pair.py with the index path,
binary directory, and output JSON path. The source fixture is from the
independently inspected upstream SCID test corpus.
