# SCID review of proposed shared metadata

Reviewed ChessDB 42317bce39579196914acfdbba5c90b1c8ba390b,
implementation/universal-metadata; source files metadata.rs,
metadata/provenance.rs, record/records.rs, record/mod.rs, parse.rs, query.rs,
tests/metadata_contract.rs. Reference SCID physical facts verified at
benini/scid 4a0d935680980ef135db089d7292bac18f76b1ca (common.h, game.cpp,
misc.cpp, codec_scid4.cpp, indexentry.h); no GPL implementation imported.

## Accept
Canonical PartialDate, Fact, Score, semantic TimeControls, borrowed
MetadataView, orthogonal lifecycle and optional HeaderReader. The native
driver should project indexed facts directly, not construct RecordAttributes
or Header for scanning. SourceProvenance is an appropriate escape hatch for
native flags/summary facts, but not a substitute for portable logical fields.

## Required feedback before metadata freeze
1. Rating semantics: SCID rating code 0 Elo, 1 generic Rating, 2 Rapid,
   3 ICCF, 4 USCF, 5 DWZ, 6 ECF (historically BCF); 7/reserved and high
   raw bits need explicit invalid/unknown disposition. Introduce typed
   rating fact (value + scheme), per color. Do not expose non-Elo as Elo
   or infer game time control from a rapid rating. Keep indexed scalar
   Elo access allocation-free and scheme-aware; allow extensible unknown
   schemes. Existing generic Elo query semantics must be explicitly reviewed.
2. EventDate is a distinct portable calendar fact. SCID index date
   encoding includes event year relative to game year; preserve raw packed
   date for malformed/absent/representation-limited cases. Add optional
   portable event-date field to metadata and logical exchange, not a PGN-only
   tag requirement. Missing and undecodable must remain distinct in owned
   records as well as native projection.
3. ECO: SCID base code plus 130 subdivisions (a, a1..a4, ..., z4);
   current ChessDB 0..127 check and 128-wide interval cannot represent the
   entire domain. Merely expanding the bound is not enough: source-specific
   subdivision schemes may disagree; define canonical base ECO and typed
   scheme-aware extensions (or prove common mapping). Base ECO searches
   should include all subdivisions, exact extension queries must not
   silently equate incompatible schemes. Test 0/1/127/128/129/130, E99z4,
   absent and out-of-domain native codes. No string formatting on hot path.
4. SCID reports half-moves modulo 1024. Do not use MainlinePlies
   (exact replay), nor ReportedMainlineMoves (full moves) for this field.
   Add independently typed source-reported ply count with precision/
   wrap/saturation semantics. Optional indexed projection; exact plies
   remain body-derived unless proven exact. Conformance beyond 1023 plies.
5. SourceProvenance owns <=24 inline bytes and heap-allocates larger
   payloads. SCID's raw index is 46/47 bytes and some native evidence needs
   more than 24 bytes; also offsets/name IDs are source-context dependent.
   Keep owned evidence for explicit export, add optional borrowed evidence
   view (schema ID, revision, source identity, bytes), preferably statically
   dispatched and usable with scratch. Support multiple provenance
   namespaces or documented envelope composition when re-exporting imported
   records; preserve origin source context when carrying source_record.
   Do not inflate common hot-path layout or allocate evidence for search.
6. Score 0 denotes SCID's no-result '*' (not evidence the game actually
   remains in progress). Agree exact mapping to Unknown/Missing vs
   Unfinished; never invent outcome from native flags. Malformed score
   values remain Undecodable with raw evidence. Keep header and authoritative
   record score consistent.
7. Names may have non-UTF8 historical byte sequences. Use validated
   encoding strategy and explicit undecodable facts; preserve raw bytes
   for strict fidelity, no lossy replacement. Native flags (including
   custom labels), stored-line codes, material and home-pawn signatures,
   native name frequencies and database-level metadata are source evidence,
   not portable search requirements.

## ScidVault action
Added native index-tail fields and retained exact raw rating and packed
event-date evidence. Header projections and portable exchange adapter are
not frozen until coordinator disposes these findings. No competing public
metadata vocabulary or production dependency on an unqualified ChessDB
candidate. Requalify CBVault/PlyByte performance for shared changes.

## Compiled proof and first performance measurement

Development-only package qualification/metadata pins the exact proposal.
No unqualified dependency was added to the production manifest.
It implements a borrowed MetadataView in src/metadata_projection.rs,
with native ECO text, conservative base-code projection, explicit
unsupported exact/unsuitable move counts, typed date and lifecycle facts,
and non-Elo rating separation. No public capability is advertised.
Four additional targeted tests pass; the combined isolated suite passes
14 tests, with the optional local fixture explicitly ignored.

On the official 1,339-game fixture, release Rust 1.97.1, 11 interleaved
samples, 1,000 scans per sample, both Elo >= 2000 and active records:
981 matches, exact per-slot equality across all paths. Median per scan:
native decoded entry 29.456 us; typed view 30.203 us; generic compiled
metadata expression 72.391 us. All three had zero allocator calls or
allocated bytes within measured loops (development allocator instrumentation;
scratch allocation outside measurement). Small corpus, no formal noise
envelope or release-level performance qualification. The generic evaluator
has a clear cost on this simple workload; keep native predicate
specialization and use shared semantics as oracle/portable fallback.
The typed view does not require owned records. Optimize selected raw
field projection before accepting a production query path.

Reproduce:
CARGO_TARGET_DIR=target cargo run --release --locked --manifest-path qualification/metadata/Cargo.toml --example metadata_bench -- /path/to/base.si4
Raw samples: docs/benchmarks/evidence/metadata-42317bc-1339.json.

## Selected-field improvement

Added checked borrowed IndexRecord projections with 8,192 generated
legacy-row comparisons against the full decoder. The projected ChessDB
view now obtains only the requested numeric facts and lazily initializes
the inline ECO text only on request. Repeated paired scan of the same
1,339 real records, exact 981 matches and per-slot parity, 11 samples
of 1,000 scans: full decoded native entry 31.044 us, raw native predicate
7.287 us, raw typed MetadataView 11.595 us, raw generic compiled
expression 49.901 us. Zero measured heap allocations/bytes in all four
timed loops. Raw measurements in metadata-selected-fields-1339.json.
Native selected-field specialization remains the intended production
execution path; the portable view and interpreter support consumers
and conformance but are not mandatory scan overhead. Results are
preliminary same-host measurements, not formal release qualification.

## Superseding integration
The coordinator has implemented the requested portable metadata semantics in
candidate 1daca4c1aa166683f19807f2b9f462ec7afc7703. ScidVault now consumes that
candidate as its normal dependency; see chessdb-first-search.md for measured
shared-first execution policy. Earlier isolated-prototype statements above
describe historical checkpoints, not the present dependency arrangement.
