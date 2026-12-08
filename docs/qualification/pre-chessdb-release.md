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
