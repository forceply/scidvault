# Imported development infrastructure

Source: https://github.com/forceply/plybyte/tree/9fa3918f2c8de299f76d912070ef62c864dfdba5

Original copyright: PlyByte contributors (2026), MIT; full license in LICENSE.

Verbatim imports: scripts/paired-bench.py, scripts/tests/test_paired.py,
benchmarks/workload-definitions.md (the latter retained here as a reference).
The runner's most recent modifying commit at this source is
adf63f870bc14303cd9773d61adfb31462bd6fe7. No algorithmic changes in this import.
These are development-only tools; they add no Rust production dependency.

The generic runner retains command arguments and error output. Use it with
public corpora only until a separate private-mode sanitization boundary exists.
Its built-in statistics are descriptive; its zero exit status on unsupported
operations is not qualification. A later mandatory gate must check comparable
status, coverage, independent digests and measured regression envelopes.
The three existing unit tests use synthetic timing values; no driver timings
or competitive conclusions may be inferred.
