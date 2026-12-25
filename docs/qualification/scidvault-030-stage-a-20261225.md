# ScidVault 0.3.0 — Stage A independent checkpoint, 2026-12-25

The dependency-only candidate `7b76f810a0ccec5e9de10ef75d47df6af1e8101b`
pins published GigaChess 0.6.0 and ChessDB/Exec/Conformance 0.5.0.
The public 0.2.0 comparison source is
`689aedfc2c05d72fe569c0195e309b586d9c8fd4`. No native optimization
candidate has been admitted on top of Stage A.

## Executed evidence

- Hosted checks: 51609416557 Rust correctness/lint, 51609416522 independent
  reader/writer conformance, 51609416531 native physical codec, 51609416570
  comparative diagnostics, 51609416625 deterministic parser robustness,
  51609416650 historical SI3, 51609416737 ChessDB metadata projection,
  and 51609416761 strict OpenSpec: all success.
- [Native comparative run 51609414503](https://github.com/forceply/scidvault/actions/runs/51609414503):
  25,000-game and rich 1,000-game corpora, 30 raw samples per arm (A, A2, B,
  official, QtScid). The receipt groups paired ratios into five blocks; do
  not reinterpret this as 30 independent randomized blocks for the final gate.
  Admitted output digests match for each reported traversal scope.
- [Query comparison run 51609418848](https://github.com/forceply/scidvault/actions/runs/51609418848):
  same corpora, 15 samples per arm, exact output fingerprint parity. Both
  physical and owned record diagnostics passed with disclosed missing-name
  normalization on 25K. The query matrix is not exhaustive ordered ID/witness
  parity on one million games.

Median total milliseconds recomputed from the raw 25K native run:

| Workload | Published A | Stage A B | Official C++ |
| --- | ---: | ---: | ---: |
| Header scan | 14.607 | 14.703 | 27.665 |
| Owned mainline | 372.090 | 372.752 | 121.654 |
| Fast mainline | 145.382 | 146.910 | 60.362 |
| Full tree | 385.796 | 385.335 | 130.861 |

Rich median total milliseconds: owned mainline 53.233 → 52.737 (official
25.397); fast mainline 20.047 → 18.958 (official 2.074); tree 72.945 →
72.277 (official 36.032). Official fast mainline uses a different
validation scope; ratios are diagnostics, not an equivalent-work speed
claim. Dependency-only effects are largely modest; 25K exact count
85.880 → 84.013 ms, opening count 91.710 → 93.007 ms, and opening first
0.418 → 0.404 ms. No broad performance improvement claim is justified.

Artifact SHA-256 anchors:
- 25K query: b92ebaa62fa2b497752ff6c8420a738a380e65eaa129d4cb8056312c66acf00f
- rich query: 9d818df1e7b082cea6cb9d593e2985bba440dc1902c0648a62d133cf0460a5c1
- 25K header: b502a62ea5440cb2259824162c116bc06231385a351228041296b8dec9155900
- 25K mainline: de4279e4d68464b63065acd192505e24adce4d0eae401ae1f8f7803e58890626
- 25K fast mainline: 53c9f86b634b5b899b2c748bedb36e6abc927f852bc922efd60d91e985e791a6
- 25K tree: 5a69a9b1f364d51656427fdd3ee95d358c2c80d670d250b3c0c5d5062920db25

## Completion disposition

Stage A small corpus evidence is accepted as a baseline checkpoint. Preserve
it and complete the targeted 100K / 1M dependency-only baseline before
attributing larger improvements. Recover admitted public goldens and assess
the four isolated candidate families separately. Then make one bounded
profiling-led optimization pass at the largest remaining SI5 traversal
bottleneck. Do not turn 0.3.0 into an open-ended universal native SCID speed
competition. Retain only measured wins, document rejected attempts and
defer any residual diagnostic gaps to 0.4.0 with exact evidence.

No release version bump, 0.3.0 candidate qualification, large-scale
requalification, downstream smoke, final package, or release workflow
generalization has yet been completed. Fresh SI5 writing, in-place edits,
new persistent indexes and CLI expansion remain out of scope.
