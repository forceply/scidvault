# SCID5 pre-ChessDB-integration native comparison

Purpose: retain a reproducible baseline before shared-contract integration and
before performance optimization. This is an internal diagnostic, not a claim
that the product-level SCID5 support milestone has been accepted.

## Reference implementations and exact scopes

| Repository | Revision | Scope in the initial hosted comparison |
| --- | --- | --- |
| benini/scid | 4a0d935680980ef135db089d7292bac18f76b1ca | Mandatory primary native C++ comparator; existing scidBaseT/IndexEntry/TagRoster, Game::Decode and GameView::mainLine APIs |
| gillesmaire/mychessbaselib | 99d52203848f5829fc412c61c781212ed93e1676 | Optional separate Qt6 C++ port; same harness where supported; no code adoption or distribution |
| bahmanm/libscid | ca7a9c4e9a8aafd57a1f733ef3bdfbc19ece7473 | Optional C API native owned game and cursor mainline; not a claim about fastest internal traversal |
| Fab2bprog/chess-scid-rw | 6253187d211ed872a3b545fc251e85fec88dd8f8 | Optional independent Rust native index/name/SG5 admission and mainline decoder |
| asdfjkl/jfxchess | 53ae3df62f217fd67cd208cca067dc93dd9376c4 | Optional Java 21 native database API; mainline projection after owned decode |
| micaherne/scid-ts | 2d7513696a3050c78be5bfd5760c1a95ba16d2bf | Existing separate raw 32-field benchmark; not the primary optimization target |

The Qt and libscid implementations are related to the official SCID codebase;
they are alternatives, not independent format oracles. Original C++ and Java
adapters are compiled in disposable external source checkouts only. No
copyleft or uncertain-license code is imported into ScidVault. No third-party
toolchain, dependency or competitor binary is installed on aiserver.

Coxswain's audited interface is PGN-mediated and its coverage is narrower.
A future export-specific comparison can admit it; do not rank its PGN
conversion against native reading. Brett and scidtopgn have no established
SI5 support at the audited pins. jja's SI5 conversion is not evidence of
native read support, and python-scid still requires a scope/build review.
The external discovery register remains open.

## Corpus and operation contract

Independently created native SI5 companions from exact CC0 Lichess 2015-11
archive prefixes at 1k, 25k, 100k and 1M, plus the independent 1k rich corpus.
The source checksum, original prefix SHA-256, produced companion checksums,
actual file sizes, environment and pinned executable digests accompany every
receipt. No proprietary database or competitor-supplied fixture is used.

Before timing, strict physical and owned comparisons run against the official
reopened game data (python-chess oracle). Logical Missing collapses empty
and question-mark names only for the owned comparison, with normalization
counts; physical names remain strict. Every timed arm must produce matching
record counts and an identical ordered digest over the defined result sink.
Extra optional competitors with failed builds or mismatched output are
explicitly reported and not timed or ranked.

Four workloads:
- header: all 32 native scalar fields and five exact raw name byte strings.
  No body traversal.
- mainline: ordered UCI mainline projection from native decoding; official
  and ScidVault arms materialize owned records, while the independent Rust
  reference can decode only the mainline. Report differing execution paths.
- fast-mainline: official GameView::mainLine, using SCID's optimized native
  view, versus the current validated ScidVault borrowed traversal. These have
  equal projected output, but different validation levels; neither is a
  substitute for the complete logical read gate.
- tree: ordered mainline and all variations, nonempty comment text and
  ordered NAGs, from owned native records. No PGN or SAN materialization in
  timed operations. Extra tags, FEN and typed metadata correctness remain
  separately verified by the independent oracle; the timed tree sink does
  not claim to compare every logical fact. Initially standard-chess only.

All workload timings separately report source open, scan and their sum,
peak process RSS, median/p95/p99 and the five randomized paired scan ratios.
Fresh processes, warm filesystem, no process-launch time. Native C++ is
compiled using upstream release flags (including upstream LTO).
Initial 30 samples per arm at 1k/25k/100k and rich; five at 1M (capacity
diagnostic; insufficient for a strict 30-sample release gate). The initial
A/A2 is same-binary control, not independent compilation.

## Reproducible pre/post integration comparison

The first successful baseline run must record its exact full ScidVault SHA
and all inspected receipts. It must not be silently replaced by post-integration
code. For later comparison, manually dispatch
scid5-native-baseline.yml with baseline_revision set to that exact full SHA.
Hosted CI fetches the pinned revision, independently builds A and A2 with
separate target directories and builds candidate B. All arms use the same
native companions, result contract, reference pins and runner in each job.
No cross-runner speedup calculation. The public API integration must preserve
this diagnostic contract or explicitly version it and requalify a common
comparison before interpreting ratios.

## Current status

Original 5M/10M capacity workflow 48159444428 is not yet complete at this
checkpoint; do not declare a result until its actual per-tier receipts and
source checksum checks have been inspected. Original owned real-corpus run
48159940317 detected a diagnostic missing-name spelling mismatch on the
first game. Physical data matched exactly. 486aece fixes only the explicitly
logical comparison, retaining the original failure and rerunning all tiers
in 48166094788. Historical and extended fixture matrices after the correction
passed (48166095257 and 48166094786). The new native baseline is submitted
on the pre-integration branch; no performance claims until its actual
compilation and parity/timing receipts pass. The old queued incomplete
baseline matrices were superseded rather than reported as passed.
