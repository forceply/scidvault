## 1. Implementation
- [x] Add lazy checked exact count capability without changing reported modulo or indexed header projection.
- [x] Fuse count-dependent opening selection with first occurrence and continuation.

## 2. Qualification
- [x] Verify all supported families, exact count/page/opening/owned parity, mixed query and error/cancellation semantics, source mutation and stale cursors.
- [x] Validate OpenSpec, format, Clippy, full tests, MSRV and matched benchmark evidence.
- [ ] Complete same-source Mac ARM hosted test and version-stamped archive/consumer checks.
- [ ] Independent review and owner publication decision.

- [ ] Requalify all root/qualification manifests against actual published GigaChess 0.6.1 and one registry nominal ChessDB identity. Verify actual SI3/SI4 standard-FEN with opponent-only castling rights; six-platform+MSRV, exact archive external consumers, real 25k/100k/1M paired exact count and common query lanes against immutable prior 0.3.1 candidate. No publication until independently inspected exact-source evidence and owner release acceptance.
