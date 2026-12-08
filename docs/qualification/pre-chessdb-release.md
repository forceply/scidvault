# Pre-ChessDB-release readiness (WIP)

Current pin remains 9412b8235a686c595d1a83fb1b1b500db6112d20.
No public ScidVault API, crates.io publication, merge or archival.
Keep the official API migration as one coordinated change.

## Format disposition
Official SCID at 4a0d935680980ef135db089d7292bac18f76b1ca,
src/codec_scid4.cpp readIndexHeader/open/readIndex, explicitly accepts
read-only versions 300..399 with 46-byte rows and version 400 with 47-byte
rows. ScidVault retains that parser envelope; actual historical producer
qualification covers version 300 only. Do not advertise independent
qualification of every intermediate version. Reject outside the envelope.
Official reader rejects bytes/rows after the declared index count; require
exact index length (including rejecting partial trailing rows), even when
declared count is zero. Missing declared rows already rejected. Official
namefileRead consumes exactly the declared names and does not require EOF;
retain that compatibility policy for trailing name bytes, which are ignored,
not logically preserved. No source modification; no repair of bad names or
index length. Invalid native name IDs remain undecodable, not silently '?'.

## New independent work
Deterministic synthetic property test: 20,000 generated/mutated bounded
body inputs with cancellable/uncancellable physical and annotated result
parity and valid scratch reuse after errors; 16,384 generated SI3/SI4 rows
with selected-field/full-decoder parity; 10,000 mutated/truncated namebase
inputs with 4096-byte retained cap. Separate hosted robustness workflow.
This is not coverage-guided fuzzing or proof of exhaustive format safety.
Local private physical/inventory diagnostic and receipt wrapper documented
in private-local.md; private source data never uploaded.

## Regression follow-up
100k independent A/A2/B run 48027946914 passed exact fingerprints:
paired B/A exact count .9851, opening count .9626, statistics .9623,
opening first .9773, exact first .9123, metadata count 1.01777;
metadata A2/A 1.00284; p95 10.721->11.113 ms. The metadata regression
replicates the earlier 1339 result. Keep it open, investigate native
unprepared selection without weakening facts/errors. No owner waiver.

## Remaining work independent of official API
- Finish regression isolation and larger parallel preparation/count
  qualification, memory and cancellation under load.
- Complete provenance history and dependency/license inventory.
- Extend matched corpus manifests to 5M/practical 10M, fully comparable
  writer and installed-application evidence where possible.
- Add coverage-guided fuzzing, malformed/resource/cancellation cases,
  verify latest cross-platform and interchange runs.
- Complete local private qualification independent semantic comparisons
  where the operator has lawful data and tools; no invented receipts.
- Prepare user-facing support matrix, loss/capability and migration docs.
## Dependent on official API
- Adopt official ChessDB/GigaChess pins and generalized piece_bb accessor.
- Resolve rating coverage and canonical metadata authorities, borrowed
  transfer, cancellation and session/exec boundary changes.
- Expose one public supported API and CLI, remove duplicated path-module
  diagnostics as appropriate, package registry-only and run downstream
  smoke examples. Rerun all correctness, benchmark and interchange gates.
- Independent review and explicit owner authorization.

## Local diagnostic verification and targeted metadata remediation
The private receipt wrapper completed twice on the upstream 1339-record
fixture under explicitly selected Latin1, with identical private member
fingerprints and stable inventories: 108604 mainline moves, 108805 total
moves, 30 variations, 62 comments and 5 NAGs. Output mode 0600 on Linux.
Receipts were removed after checking; no source data was uploaded.
This is public-fixture workflow qualification, not private-corpus testing.

F17: unprepared single-event exact count resolves native name IDs once
with the shared text matcher, then counts native active rows without
per-record text normalization. Only when event name cardinality <= 1/8
of record count and resolution is unambiguous (zero or one matching ID);
no persistent cache, no body reads. Undecodable dictionaries, ambiguous
folds or invalid active row IDs fall back to canonical execution.
Case/absent/missing/deleted and invalid-ID tests use reference evaluation.
Synthetic 100k metadata-only fixture, 35324 matches, 31 alternating
pairs: generic reference 9.181372 ms, native 1.680098 ms. Both include
query preparation; no persistent accelerator. This is not yet a paired
cross-revision real-corpus regression closure. The existing hosted
header-page and unprepared-session controls now exercise the path.
The threshold is an experimental conservative heuristic, not proven
optimal on every name distribution. No blanket waiver of metadata
regressions or claim about other query shapes.

## Large capacity and provenance follow-up
Brett complete reachable selected-path commit history reviewed and
license/third-party notices reconciled; see docs/provenance/brett-scid.md.
Locked dependency declarations captured from cargo metadata. All 12
workspace packages including ScidVault have permissive declared licenses
(MIT, Apache-2.0, Zlib and Unicode-3.0 alternatives/conditions).
Final dependency inventory and binary notice packaging must be regenerated
after coordinated repin. No legal or full transitive source audit claim.

Large 5M/10M capacity jobs use consecutive checksum-pinned Lichess
standard rated archives: Nov/Dec 2015 for 5M; add Jan 2016 for 10M.
Published counts 3,595,776 / 4,161,162 / 4,770,357 are sufficient;
source archive checksums verified against official list, CC0 source.
Explicit Site-only projection with exact prefix hashes retained; no
production normalization or repeated games. Independently pinned strict
scidtopgn writer, native count checked, file-backed scan fingerprint
parity with independently compiled baseline, five A/A2/B rounds and
parallel preparation diagnostics. Bounded single-archive download,
no decompressed full archive copies; projected PGN is removed after import.
Only aggregate evidence is retained. These capacity runs are deliberately
focused, not exhaustive large-scale cross-driver qualification; native
limits, available runner resources or import failures block acceptance.
The 5-pair control is not a replacement for the 30-pair regression gate.
Local two-record projection and five-round window-only harness smoke
passed; hosted large tiers not yet completed.

Coverage-guided parser target now has its own locked development package.
Eleven synthetic seeds cover four decoder modes. Stable harness smoke
1000 inputs and locked check passed; not instrumented coverage evidence.
Hosted pinned nightly/cargo-fuzz ASan run capped at 200000 iterations or
180 seconds, input length 131072, 2048 MiB RSS limit, 5 s input timeout.
No new production dependency. Inspect hosted result before qualification;
coverage-guided tests are bounded diagnostics, not exhaustive proof.

## Native writer and sanitizer follow-up
Coverage-guided hosted run 48037951505 passed 200,000 iterations with
ASan, 1167 coverage edges, 3172 features, 655 generated corpus inputs,
261 MiB reported fuzzer RSS. Retained aggregate logs under
docs/qualification/evidence/48037951505. This is a bounded run on
synthetic seeds, not exhaustive safety qualification.

Native streaming copy benchmark consumes owned canonical ChessDB
records one at a time from bounded native file windows, with source
provenance omission explicitly approved and reported-count changes
refused. No PGN intermediary. Local historical 1339-game fixture
with explicit Latin1: 38.987353 ms copy/finalization, 0.259338 ms
open, 300663 output bytes, 11944 KiB process peak RSS; 1339
source-evidence omissions, zero reported-count losses. Same-reader
reopened logical tree and roster TSV exactly matched the source.
Single diagnostic run, no independent throughput claim.

New hosted paired writer comparison uses pinned Brett, pinned official
SCID and python-chess. Same real 1k and generated rich 1k source
triples, seven rotated pairs each, fresh destinations, independent
SCID reopen of every output; compare headers, starting position,
moves/variations, comment attachment and NAG semantics, with PGN
normalization only in the verification oracle. Record errors and
mismatch categories, copy/open timing, bytes, peak process RSS and
source/output hashes. Refuse speed ranking when any output fails
semantic parity. This compares end-to-end native read/write pipelines,
not isolated writer algorithms or identical durability guarantees.
SCID flags and nonsemantic physical fields are outside this logical
comparison; existing strict independent summary/index gates remain.
25k and larger writer performance, durability comparison and actual
multi-handle resource admission remain outstanding.

## Recovered hosted results (2026-12-08)
48037567142: both 5M and 10M independent scidtopgn imports reported
the exact requested counts, with actual projected name cardinalities
81,291/4,776 and 121,103/8,960 player/event names respectively.
The harness incorrectly expected a bare integer instead of the pinned
CLI's "<count> games" output. Corrected assertion against both retained
receipts; no scan or preparation qualification completed on that run.
Rerun both tiers; do not call this a capacity pass until post-import
fingerprints and measurements complete. Raw failure evidence retained.

48037567043 passed one-million session and prefix qualification.
All 1M certified, 125,000 B bitmap, preparation 4504.464 ms.
Exact count initial 4212.943->6.951 ms, e4 4444.905->264.742,
d4 4395.483->174.272, c4 4297.850->84.209. Opening count e4
4834.647->259.014, d4 4794.856->170.256, c4 4690.172->86.943.
Actual source-bound sessions, preparation separately measured,
exact result parity. Retained full hosted evidence.

48039216731 passed 100k independent unprepared control. Metadata
count median 6.386624->1.686598 ms, paired B/A 0.263416,
A2/A 1.002251. F17 closes the replicated regression for the tested
single-event count; no blanket claim about other metadata shapes.
Other five paired ratios 0.999323 exact count, 0.994292 opening count,
0.991613 statistics, 0.999044 opening first, 1.002318 exact first.
Exact-first +0.23% close to A/A +0.17%; retain raw evidence.
Parallel count on 4 available logical CPUs, 100k: exact
428.955/215.788/166.204/174.094 ms for 1/2/4/8 workers;
mixed 1093.966/544.121/433.863/441.876. All six workloads
four-worker median best; eight oversubscribes this runner.
Preparation 427.035/214.489/168.499/175.851 ms, identical 12,504 B.
Explicit policy remains default; choose no fixed global worker count.

48039216849 independent native writer passed every ScidVault output
(7 rounds each on plain/rich 1k) with exact normalized logical facts.
Plain copy median 15.588 ms, open 0.090 ms, RSS 4056 KiB;
rich copy 86.101 ms, open 0.064 ms, RSS 4796 KiB. Brett plain
returns success but loses/differs in comments on seven games in
each output; rich fails with "SCID piece list has no piece on g2".
Do not rank performance because operations are not semantically equal.
Retain failure evidence and investigate reproducible public fixture
for separate upstream communication subject to owner authorization.

## Extended writer and resource gates
Extend the paired native writer comparison to 25k real games, five
rotated pairs, still independently reopen every measured output with
official SCID. Precompute the exact normalized reference in a temporary
JSONL file (not a digest-only comparison); parse each output once with
python-chess, preserving roster/start/moves/variations/NAG/comments
and header comparison. No production PGN path. Add authored positive
and negative oracle controls. The previous 1k parity and competitor
failures remain the accepted evidence until hosted results arrive.

Separate 100k resource workflow uses a checksum-pinned real source
with explicit Site-only benchmark projection, 5 randomized fresh
process rounds per open/count/prepare worker setting, GNU time RSS,
user and system CPU, elapsed operation and retained bitmap bytes.
Additional 10 ms deadline count/prepare cases at 1/2/4/8 workers must
return Cancelled, publish no partial cache, and allow correct successful
retry on the same handle. Timing and RSS for those cases include a
separate retry measurement, not a normal operation performance sample.
Deadline expiry does not guarantee which individual worker first
observes cancellation. No universal latency or RSS bound asserted.
Per-handle concurrency limits remain, not process-wide admission.
Heavy qualification dispatched to hosted CI; only syntax/compile
checks locally.

## Resource results and pre-integration review
Hosted resource run 48099904798 passed on 100k real games, 4 available
logical CPUs. Median count 1/2/4/8 workers 607.595/306.494/247.071/
255.230 ms, peak process RSS 9156/10176/12344/16444 KiB.
Preparation 607.815/303.617/258.769/263.208 ms, peak RSS
9168/10180/12280/16304 KiB. All eight 10 ms deadline checks returned
Cancelled, elapsed 10.09–11.09 ms; same-handle retries succeeded and
no partial verification was published. Source hashes identical.
Retained raw resource evidence. Explicit worker policy remains; eight
workers consume extra memory and do not help this four-CPU host.

Writer encoding now bounds the accumulated tag and NAG inventory
before buffer growth and polls cancellation through large tag/NAG lists.
Targeted oversized inventory and scratch reuse tests are part of
hosted Rust qualification; no heavy local build. New acceptance
dossier v0.1-preintegration.md consolidates actual capability, strict
loss, resource and evidence boundaries. It supersedes historical
"not run" statements in earlier investigation notes, not the active
OpenSpec's final release requirements.


## Recovered Scid vs. PC and 25k writer acceptance
48102639907 passed actual Scid vs. PC 4.27 standalone writer and reader
on authored 5 and generated rich 1000, independent physical, logical
and cross-copy semantic comparisons; 241448 moves, 51888 variations,
177240 comments, 184205 NAGs. No reported-count losses, source and
output hashes unchanged after reopen. Native copy receipt explicitly
approves only opaque source evidence replacement. Actual GUI and
private data not tested.
48099904722: all five 25k ScidVault copy outputs independently equal,
median 448.877 ms, 10940 KiB peak RSS, 7263567 bytes; ordinary 1k and
rich 1k also passed seven repetitions each. Brett 25k outputs differ
in comments on 134 games per sample; rich fails at piece-list lookup.
Do not rank unequal pipelines. Latest own-bound change passed independent
SCID4 run 48101825651, with exact raw index-summary and header parity
on 3005 authored/rich/heldout fresh creations. All raw evidence retained.
