# SCID5 research and independent capability disposition

## Audited inputs
- Brett HEAD 61cf21fa7f9a05f7031df5287e20b04741d9a7be, checked 2026-12-08.
  docs/SCID.md explicitly rejects SI5; src/scid.rs uses header-bearing
  SI3/4; src/scid/writer.rs only permits .si4. Neither an SI5 reader nor
  SI5 writer exists in this revision. No repairable Brett SI5 implementation.
- Official SCID 4a0d935680980ef135db089d7292bac18f76b1ca,
  src/codec_scid5.h, Git blob 67186fbe117de49052e6fbbc295528af4f5db82b.
  File copyright 2022 Fulvio Benini, explicit MIT grant, retained notice.
  Original Rust research implementation based on documented layout facts;
  no C++ or GPL code linked or copied. All official executable oracle use
  remains isolated in hosted CI. File-level MIT status does not extend to
  the full application or all includes.
- Informal asdfjkl/si5spec a4b3cf9e08f2cd98dd810f0febeeb8db5e59824c,
  cross-check only; not authoritative and no implementation imported.

## Differences and coverage
| Area | SCID5 | Present research |
| --- | --- | --- |
| Index | Headerless 56-byte little-endian rows | All fields, reversible bit-level codec |
| Offset | 47 bits, 17-bit length, 128 KiB blocks | Checked range and block boundary, high-offset arithmetic tests |
| Namebase | Typed varint records, separate IDs per kind | Borrowed raw bytes; checked varints and IDs; DB info retained |
| Names | Larger ID/length space, no legacy front coding | No 255-byte legacy truncation; bounded span inventory |
| Dates | Independent absolute packed game/event dates | Both physical values decoded; portable projection pending |
| Ratings | 12-bit value, 3-bit type | Raw values/types decoded, semantic qualification pending |
| Variant | Explicit Chess960 bit | Authoritative variant used in research move scan |
| Moves | Shared SCID opcodes | Board96/moves2 research scan, no PGN in codec |
| Comments | Shared sparse/dense/hybrid layout | Existing strict decoder; historical ambiguity remains |
| Database metadata | Append-only info records, last-known value | Raw entries retained; logical access and write pending |
| Flags/summaries | Full native 22-bit flags and summaries | Raw fields reversible; no new pruning enabled |
| Write | Headerless row, typed names, game body | Row encoder only; no general SI5 logical writer |

## Repair work and verification
Chess960 exposed two issues in existing shared move primitives: sequential
slot relocation cannot handle a stationary king/rook or swapped origins;
castle side cannot be inferred from king displacement. Resolve both slots
before updating and choose side from rook origin relative to king. Legacy
scan remains const-specialized, and SI3/4 source dispatch is unchanged.
49 legal white castling geometries checked locally; 8192 arbitrary rows
roundtrip bit-for-bit; malformed varint, truncated name, high-offset and
block crossing checks. Full Rust tests 43 passed, 2 external fixtures
ignored; Clippy passed. No independent corpus acceptance based on these
unit tests alone. Separate hosted test creates SI5 using official SCID,
checks generated Chess960 geometry, authored annotations and 1,000 rich
games against independently parsed input and official export; preserves
castling identity in canonical UCI. Failures are blockers, not exceptions.
The research harness currently reads whole bodies for diagnostics only;
production must use bounded positional/windowed reads.

## Release disposition
SCID5 READ: deferred/unsupported in the first release candidate unless
whole read capability is independently qualified. No variant-limited
or header-only public format support. Requires integration with borrowed
metadata, exact logical record/annotation/lifecycle semantics, explicit
encoding, cancellation, bounded file IO/name memory, source identity,
real independent corpus, six-platform and paired regression evidence.

SCID5 WRITE: separately deferred/unsupported. A reversible physical row
codec is not a logical writer. Must create all three members from canonical
records, support full SCID5-representable metadata and Chess960, explicit
nonrepresentable-field policy, proper native summary derivation, safe staged
installation, fault tests and independent official reopen. No in-place
mutation claims. Reuse qualified shared body primitives only; do not create
an SI4 intermediary, and do not inherit SI4 relative event-date or name-ID
bounds. SI5 does not have SCID4's header or front-coded names.

This is a provisional engineering disposition: neither public format
capability is enabled. The initial release's existing SI3/4 gates take
precedence; reevaluate read and write independently using actual evidence,
not assumed similarity. If the remaining work cannot satisfy the standard,
keep that whole capability deferred.

## Owner disposition for v0.1.0 (2026-12-08)
Both SI5 capabilities are deferred unconditionally from the initial release.
Roadmap records separate future read and creation milestones. Research CI is
manual-only and the physical research module is test-only. Run 48007857821
passed the five authored standard-chess cases; failed on Chess960 geometry
record 28 (UnsupportedVariant). Do not claim whole SI5 qualification.
Preserve this failure for the subsequent SI5 proposal.
