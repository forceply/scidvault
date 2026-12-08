# Development-only parser fuzzing
The separate package uses the exact ScidVault codec and dependency pin.
Synthetic seeds only. Four branches exercise physical and annotated body
parsers, index rows, and bounded namebase parsing; verify cancellable vs
uncancellable status and reusable scratch, selected-field decode parity,
and memory budget. No new runtime dependency.
For an instrumented run, use the pinned nightly and cargo-fuzz version in
.github/workflows/coverage-fuzz.yml. The bounded hosted run uses ASan and
coverage-guided mutation; the stable local harness smoke merely checks
that the target executes, not sanitizer or coverage qualification.
Review failure logs locally before sharing any extra generated inputs.
Never add private databases to the corpus. Re-pin this isolated lock
alongside the official ChessDB/GigaChess integration.
