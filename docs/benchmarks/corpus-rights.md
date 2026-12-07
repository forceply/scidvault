# Initial corpus rights audit — 2026-12-07

This is a source-level screening, not a completed versioned corpus manifest.
A public corpus must still have exact source and output hashes, source version,
counts, acquisition and generation recipes, license notices and native parity.

| Candidate | Published terms / evidence | Disposition |
| --- | --- | --- |
| Lichess Open Database | CC0; https://database.lichess.org/ explicitly permits commercial use and redistribution | Preferred public source; use exact checksum-pinned CBVault source and original annotation recipes |
| Lumbra main | CC BY-NC 4.0; https://lumbrasgigabase.com/en/ | Exclude from public canonical CI; local use only when terms permit; no unrestricted redistribution |
| Lumbra separate Lichess data | CC BY-SA 4.0, same source | Separate candidate only after attribution/share-alike and per-release provenance check |
| Gaby | https://gaby.tribychess.org/ states Lichess part CC BY-SA 4.0, other part CC BY-NC 4.0; attribution Based on Gaby © Yosha Iglesias, gaby.tribychess.org | Do not use combined archive in public CI. SA part requires independent provenance and license compliance; NC part excluded from public canonical CI |
| Historical SCID databases and official fixtures | https://sources.debian.org/src/scid/1%3A4.7.4%2Bdfsg1-2/COPYING identifies separate database copyright | Quarantine until per-file rights verified; GPL program license is not blanket data permission |
| Brett | https://github.com/Lakis01/Brett/blob/61cf21fa7f9a05f7031df5287e20b04741d9a7be/docs/PROVENANCE.md describes inline public-domain Opera Game and generated SCID tests; LICENSE excludes optional ICCF DB from MIT | Use generated fixtures after verifying individual sources/notices; no ICCF/reference DB, photo packs or restricted assets |
| Original synthetic fixtures | Author and license to be recorded per fixture | Generate and explicitly dedicate/authorize for redistribution; no private copied annotations or game data |

The official Lichess CC0 database is distinct from separately licensed compiled
broadcast collections. Do not infer that every dataset derived from Lichess
is CC0. No external database was acquired, uploaded or redistributed here.
For an OTB tier investigate the independently licensed sources individually;
do not treat NC datasets as unrestricted.

## Brett baseline qualification gaps

Pinned HEAD: 61cf21fa7f9a05f7031df5287e20b04741d9a7be.
The upstream SCID documentation describes native SCID3/4 read and SCID4
export, public-domain generated roundtrips, a five-game independent SCID vs. PC
4.27 cross-reader check and a 49,780-game local read benchmark. It explicitly
says real SCID3 corpus validation was absent, SCID5 unsupported, and clocks
represented in comment text. Those are upstream claims, not ScidVault results.
The existing scid_report/scid_export examples are promising GUI-free starting
points. SCID3 real corpus, complete field matrix, equivalent accelerator/search
coverage and all independently tested write paths remain mandatory. Upstream
MIT statement and provenance audit are useful evidence, not a substitute
for our per-component history review.

## Paired publisher-format corpus: Lumbra's Gigabase
Publisher download area: https://lumbrasgigabase.com/en/download-area-en/
Reviewed 2026-12-08; 2026-12-01 release. Main collection CC BY-NC 4.0.
Treat as restricted pending approval of intended use; do not redistribute
archives, derived records or identifying artifacts through public CI.
The OTB SCID4 edition is a subset because its publisher excludes games
where both ratings are 1–1799 to accommodate native file-size constraints.
Do not compare against the full PGN as if the two were identical. SCID5
is an independent future target, not currently a supported import.

Paired qualification requirements: exact release and edition; local source
hashes and original manifests; explicit expected publisher exclusions;
source read-only; streaming normalized record identity (start, metadata,
moves2 mainline and independently checked tree/annotations), disk-backed
duplicate-aware multiset comparison; categorize missing/extra records and
field differences separately from publication filters. Run both native
record reconstruction and independent PGN-to-native logical export when
the latter is implemented. Reopen output independently. Benchmark same
logical subset and record count; never use PGN text as native storage or
conversion intermediate. Reuse the ForcePly PGN parser and canonical
ChessDB types rather than inventing another public record model.
No Lumbra data acquired or benchmarked in this checkpoint. Current aiserver
disk space is insufficient for safe complete OTB paired extraction,
reconstruction and independent comparison; use authorized external
read-only corpus storage plus bounded temporary output on adequate disk.

Owner decision: defer Lumbra paired-release work. It is not a release
blocker; prioritize independently generated identical logical CC0 inputs.
