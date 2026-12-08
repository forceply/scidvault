# SCID5 benchmark admission — correctness before performance

The owner's current milestone order is explicit:

1. Implement and independently qualify complete SI5 native and logical
   read support, then make every supported v0.1 read operation work on
   SI5. Establish CI and collect initial native baseline diagnostics.
2. After correctness acceptance, optimize maximum practical performance
   and compare against actual alternative SI5 readers on equal work.
   No regression waiver, no silently reduced fidelity, no unsupported
   operations scored as zero cost.

## Executable infrastructure established

| Gate | Workflow | Scope |
| --- | --- | --- |
| Native independent input/reopen | scid5-research.yml | 48160288217 8/8 physical/owned fixture cases including Chess960 EP/promotion/null and bounded batch import |
| Raw index extraction | scid5-raw-oracle.yml | all 32 scalar fields versus independently compiled scid-ts, real producer and arbitrary rows |
| Raw-field comparative diagnostics | scid5-raw-bench.yml | 48163899060 passed; same scalar digest, 30 samples per arm, same-binary A/A2 control, 112 native and 100k/1M arbitrary rows |
| Historical producers | historical-scid5.yml | 48163630429 6/6; exact 5.0.2 authored writer-loss classification, strict original-input failure retained, owned/reopen parity |
| Native cross-platform | native-codec-runtime.yml | six Linux/Windows/macOS architectures; original SI5 fixture consumer test |
| Robustness | coverage-fuzz.yml, rust-checks.yml | bounded ASan, strict Rust, active cancellation and failure/retry |
| Real corpus | scid5-scale.yml | exact unnormalized 1k/25k/100k/1M CC0 prefixes; physical parity and diagnostic timings passed 48143215292; expanded owned parity required in 48159940317 |
| Native capacity | scid5-capacity.yml | 5M/10M exact consecutive archive prefixes, 500k import batches and streaming parity; 48159444428 pending |
| Private receipt | scid5-private-harness.yml | synthetic-only privacy/repeat/malformed-input gate passed 48160052189 |
| Namebase diagnostics | scid5-namebench.yml | 48158801632 confirms +14.70%/+2.04% paired parse regression; no waiver |

The real corpus workflow separates source admission, full header scan
and annotated validated traversal. It retains samples, native file
checksums, exact source prefix, environment, independent receipt and
peak process RSS. These are five-run diagnostic observations, not the
full 30-sample paired Q5 gate. The validated-record path currently
validates then traverses again; later optimization can eliminate this
duplication only with exact end-to-end parity.

## External comparison registry

| Reader | Pin | Admitted comparison today | Qualification needed |
| --- | --- | --- | --- |
| Official SCID | 4a0d935680980ef135db089d7292bac18f76b1ca | independent producer and reopen oracle | measure actual native header and record access through an equivalent result sink; PGN export separately |
| scid-ts | 2d7513696a3050c78be5bfd5760c1a95ba16d2bf | raw SI5 row field extraction, verified; 48163899060 paired diagnostic | verify header identities, ordinary and annotated records, variant/metadata/loss limits; type-only build adjustment disclosed |
| Coxswain | 85fc2a97c0d37f92a9ac58974a39e5754fe048f5 | none yet | independent full result parity for supported scopes; PGN-mediated output is separate; documented partial reader limitations |
| chess-scid-rw | 6253187d211ed872a3b545fc251e85fec88dd8f8 | none yet | isolated executable, check real SI5 reads and comparable results; PGN-mediated results separate |
| python-scid, jfxchess, libscid | pinned in permissive-first inventory | none yet | reproduce public read API, exact revision/build, scoped fidelity and license-safe external harness |
| Brett | 61cf21fa7f9a05f7031df5287e20b04741d9a7be | not admitted for SI5 at audited revision | refresh actual implementation, do not assume support from SI4 |
| PlyByte and CBVault | final accepted common contract TBD | cross-format only, not SI5 reader substitutes | same logical corpus and exact shared query/record semantics |

Refresh source discovery and pins before performance acceptance. A
reader may qualify for one operation without qualifying for all SI5
features. Never present raw-field, header-only, mainline-only, PGN
conversion, full annotations, or native query timing as the same
workload. Report unsupported and mismatched cases with actual receipts,
not speed rankings.

## Performance phase acceptance

For each equivalent operation, first verify exact independent output
fingerprint (including metadata, variant, branch/annotation placement,
stable identities and applicable error semantics). Then run same-runner
release builds, identical input and result sink, documented process
and cache state, independent A/A2 controls and candidate arms, at least
five randomized rounds and 30 samples per arm; retain paired median,
p95/p99, spread, allocations, peak RSS and native file size. For larger
capacity-only diagnostics, label sample-count limitations. Separate
preparation/open cost and query/read cost; do not exclude required
work on one side. Keep SI3/4 regression gates.

The 5M and 10M native capacity workflow now uses the existing pinned
consecutive archive manifest, bounded independent import batches,
explicit admission caps, and no SI4 normalization. Execution and
inspection remain mandatory; do not claim 10M+ beyond tested tiers. Cross-format common subsets are
separate. Full public ChessDB/CLI adoption depends on the accepted
v0.1 and final official ChessDB integration; do not publish a temporary
API. The current benchmark harness establishes the first baseline
rather than an unearned comparative ranking.
