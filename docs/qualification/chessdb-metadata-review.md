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
