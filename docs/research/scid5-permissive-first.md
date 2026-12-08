# SCID5 permissive-first source audit (2026-12-08, WIP)

Scope: repository/package discovery, current HEAD metadata, pinned
relevant source and license review, existing ScidVault research.
This is not an exhaustive proof that no other implementation exists.
Refresh before expensive research. Admit code at file and dependency
level, not merely from a repository badge.

## Source inventory

| Source / revision | Disposition |
| --- | --- |
| ScidVault adeb387, baseline 7fddfa3 | Existing strict SI5 row/name/range codec and Board96/moves2 body decoder; reuse rather than rewrite. |
| benini/scid 4a0d935680980ef135db089d7292bac18f76b1ca | Authoritative MIT codec_scid5.h blob 67186fbe117de49052e6fbbc295528af4f5db82b (Fulvio Benini 2022); MIT bytebuf.h b60305b03f8687944ee12821548305fe09dc93b4 (2019). Existing layout foundation; preserve notices. Full application is separate GPL oracle. |
| Same SCID pin, filemap.h e3038f72818dfcce87cf24f00e176e365a746122 | MIT, 2026. Candidate mapped-access techniques; compare with existing positional/windowed IO, do not assume mapping is superior. |
| Same SCID pin, pgn_encode.h 59bd6f10a546d7612a4f7aee0b16aff31e78910f, pgn_lexer.h 9e5aad2869dd49af5ec35e2a5b4f94af8ab33f19 | MIT. Future text boundary only, not native read execution. |
| mwo-dk/coxswain 85fc2a97c0d37f92a9ac58974a39e5754fe048f5 | MIT license 12bf408054a8a2db42e8f6f12740889a65c5b938, Michael W. Olesen and Jimmy Tønners (2026). Independent Rust reader scid.rs 46a5fee6252a41637b17faee798e99f6e74c2b78. Selected tests and implementation techniques, not wholesale import. |
| Lakis01/Brett 61cf21fa7f9a05f7031df5287e20b04741d9a7be | Existing selected MIT read/write provenance audited; no SI5 at pin. Reuse integrated foundations, monitor upstream. |
| nefus/python-scid bb92f0a012e374bcb9af41d1e51e74b0ee8db051 | SI4/5 advertised, README MIT claim, no standalone license or package license declaration at pin; GPL python-chess dependency. Seek explicit grant and provenance before adaptation. |
| asdfjkl/si5spec a4b3cf9e08f2cd98dd810f0febeeb8db5e59824c | Informal layout reference, no license detected; no code/text imported. |
| gillesmaire/mychessbaselib 99d52203848f5829fc412c61c781212ed93e1676 | Qt6 port, no repository license detected; bytebuf.h identical to official MIT blob, codec_scid5.h differs. Prefer original licensed source. |
| Fab2bprog/chess-scid-rw 6253187d211ed872a3b545fc251e85fec88dd8f8 | GPL-3.0 Rust SI4/5 read/write, PGN pipeline; external oracle only. |
| asdfjkl/jfxchess 53ae3df62f217fd67cd208cca067dc93dd9376c4 | GPL-2.0 Java SI5 read/write; independent oracle only. |
| bahmanm/libscid ca7a9c4e9a8aafd57a1f733ef3bdfbc19ece7473 | GPL-2.0, verify exact SI5 coverage for separate oracle. |
| intermezzo-chess/scidtopgn e962e4dabd40cf40119e70092c14e9a505e57f3a | Copyleft external SI4 writer/oracle; no SI5 capability established at pin. |
| jja 0.10.0 | GPL-3.0-or-later, documented CBH-to-SI5 conversion. Pin exact release package and test coverage before external oracle admission. |

## Coxswain detailed inspection

Source explicitly describes independent work from SCID-written file
layout. Five touching commits returned by GitHub path-history API:
8b92683118877a552340ec7fa0d3248a470b94be (initial SI4, Oct 24);
63075371d5d72486d6c1f592ae4c4970c5138ddc (SI5, Oct 25);
2dbdcc73da2616b49e614d9c8707dc0eb18d0a81 (deleted IDs/name caps);
c635c51938e1351bc7ea99192f75d1facf99f292 (name caps);
42cec1328bb910049b799b960dd19264d1dcabfd (Nov 5, SCID5.2,
47-bit offsets, delete flag, interleaved DB info).
All five attributed to Michael W. Olesen. Full transitive provenance
admission required before copying implementation. No source copied.

Useful: independent 30-game SI4/5 test pair with shared SG bytes,
SCID4.7 and SCID5.1 producers, handwritten/random input and SCID export
according to source comments. Verify underlying fixture rights before
redistribution or hosted use. Deleted-row identity, 47-bit offsets,
interleaved database-info records, size caps, custom-start piece slots,
castling and streaming index access are relevant. Adapt original authored
equivalent tests, preserve source IDs (not compacted UI IDs).

Not suitable wholesale: PGN materialization and SAN generation,
ignored variant bit beyond round mask, ignored rating kinds/ECO
subdivisions/most native flags, malformed-date clamp, partial malformed
name/record acceptance, index count flooring, 64-tag cap, modified
comment text, boxed strings and repeated file open. These are weaker
than our native direct and strict semantics. No second chess model or
cozy-chess dependency. Do not infer equivalent benchmark performance.

## First concrete engineering gate

Recover the earlier SI5 failure, run independent authored, rich and
Chess960 cases separately so the variant failure cannot mask other
results. Record original row variant bit, raw tag and FEN declarations
and independent oracle output before selecting the repair. Replace the
research-only whole SG5 read with existing source-member checked
bounded access. Prove actual reads beyond 4 GiB using an authored
sparse fixture on hosted Linux. Reuse existing interleaving and range
tests; add deleted-row source identity and all typed field checks.
Only after these gates decide whether additional permissive code is
needed. No clean-room or original format research initiated.

## Discovery record

GitHub repository searches scid5, si5 chess, scid chess database reader,
scid chess database language:Rust, plus web searches for SI5 MIT/BSD/
Apache implementations, packages and related projects. Inspected HEAD
license metadata for relevant repositories, pinned Coxswain source and
history, official file-level MIT grants and earlier ScidVault audit.
No claim of exhaustive coverage; refresh source registry continuously.

## Discovery refresh — second physical checkpoint

GitHub repository searches scid5, si5 chess, chess scid database
language:Rust, scid chess reader, scid chess typescript; source search
codec_scid5.h. Existing pinned Coxswain, Brett and official SCID HEADs
were unchanged. Three additional candidates:

- micaherne/scid-ts, 2d7513696a3050c78be5bfd5760c1a95ba16d2bf.
  MIT license blob bfa55df9b8b424bae68299b9460bfa342d2f7fb6,
  copyright Michael Aherne. src/codec5.ts blob
  f742eb07dbe65971dcec0cea6c6c5b172f95ae17; src/types.ts blob
  1f1bc638f75869a538fddd7ed3fa4ff891ea8fc8; both are used only
  via the upstream isolated compiled raw-field oracle, with pinned
  package-lock a0291a5013d1acc4942f64437d6468914a886273.
  Path history: f581ee0b4a2328597d11a073402cdb253d35a634,
  3079500c15284b9aca895080f82b69ee89252524,
  2d7513696a3050c78be5bfd5760c1a95ba16d2bf (all Michael Aherne).
  No production code, third-party fixtures, or dependency adopted.
  Its current source includes SI4/SI5 creation, update and compaction
  despite stale read-only README. Evaluate these for later write scope,
  not as an admitted write solution. Read implementation rounds partial
  indexes down, uses 32-bit JS bitwise varints, returns partial names on
  truncation, decodes UTF-8 eagerly, repeatedly opens game file and has a
  separate board model with directional castle decoding. Not suitable
  as production reader. All raw index fields are exposed, including
  47-bit offset (within exact JS integer range), making the existing
  implementation a useful raw-field comparator for full-width rows.
  No claim of full conformance or benchmark equivalence.
- Dropheart/fyp ebc83856810664d9aab2781dae03fa8ac54e816f,
  comparison/data/parse_scid5.ts blob 5e0a5b3c7d7228e021c73c6177e4439648a27481;
  no repository license identified, not admitted.
- SimzyGit/Trait64 bcb54db2126d33649e30e398726b46ebbb900547,
  AGPL-3.0; tests/scid/README.md identifies SCID test material. No
  code or fixtures imported; external oracle only if applicable.

No external upstream contact or license grant requested without owner
authorization. Registry discovery and complete function-level assessment
remain open; no claim of exhaustive coverage.
