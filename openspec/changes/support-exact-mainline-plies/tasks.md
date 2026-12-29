## 1. Implementation
- [x] Add lazy checked exact count capability without changing reported modulo or indexed header projection.
- [x] Fuse count-dependent opening selection with first occurrence and continuation.

## 2. Qualification
- [x] Verify all supported families, exact count/page/opening/owned parity, mixed query and error/cancellation semantics, source mutation and stale cursors.
- [x] Validate OpenSpec, format, Clippy, full tests, MSRV and matched benchmark evidence.
- [ ] Complete same-source Mac ARM hosted test and version-stamped archive/consumer checks.
- [ ] Independent review and owner publication decision.
