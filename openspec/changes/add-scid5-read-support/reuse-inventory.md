# Living functional reuse inventory

Starting decisions based on the pinned source audit at 740ea43.
This is an implementation worklist; candidate admission and benchmarks
remain pending where explicitly indicated. Keep each row updated with
exact admitted path/revision, attribution, tests and disposition.

| Functionality | Existing solution / first candidate | Initial disposition and next proof |
| --- | --- | --- |
| Full SI5 56-byte row | Existing research; official MIT codec_scid5.h | Reused physical layout; selective/full parity passed; 8,306 rows x 32 raw fields matched independent MIT scid-ts oracle (48134166292); generation dispatch still pending |
| Varint/namebase and DB info | Existing research + MIT official codec | Reused MIT layout and info-key rules; bounded span admission and latest/history tests passed; independent duplicate/long-name/info parity passed 48134704652; timing pending |
| >4 GiB access | Existing source members, Coxswain high-offset test | Adapted original sparse test; actual >4 GiB native replay passed 48130629021; source immutability passed 48132419351 |
| Streaming index / name layout | Existing source; Coxswain streams index; MIT filemap.h | Benchmark bounded access vs permitted alternatives, no wholesale import |
| Standard body opcodes and tag decode | Existing qualified SI3/4, official MIT ByteBuffer | Reuse; compare SI5 producer and tag encoding edge cases |
| Chess960 slot state/castling | Existing experimental fixes, GigaChess, official MIT fields, Coxswain castle handling | Reused Board96 and slot primitives; row 28 diagnosis and 112 geometries passed 48132419351; all 960 starts pending |
| Annotation layout and target traversal | Existing compact matcher and native scan | Reuse; compare full logical attachment parity, no PGN materialization |
| Header and canonical metadata | Existing typed projection, final ChessDB | Adapt native field widths, absolute dates, variant, rating coverage, raw provenance; official contract gate |
| Deleted rows and stable identity | Existing lifecycle API, Coxswain deleted-row tests | Physical stable IDs and official deleted flag passed 48134704652; logical query filtering pending |
| Search/queries/occurrences/opening | Existing native executors and shared ChessDB contracts | Reuse; variant-aware parity and independent results |
| Native acceleration | Existing name resolution/postings, verified summaries, bounded workers | Reuse only qualified domain; compare prepared/unprepared, never trust raw summaries |
| Logical conversion from SI5 | Existing shared direct record contract and target writers | Adapt on official baseline, strict target capability/loss qualification |
| Independent fixtures | Official producers, existing authored/rich/held-out harness, Coxswain test pair | Fixture rights admission before reuse; generate own alternatives |
| Alternative SI5 solutions | python-scid, Qt port, GPL readers/writers, upstream changes | MIT scid-ts admitted for isolated raw-index comparison only (48134166292); others clearance/oracle only; no code imports |
| SI5 creation/mutation | Official codec has related functions, other writers exist | Deferred as distinct future capability, not part of this change |

For every admitted external implementation or test, add provenance
entry: repository URL, commit and blob, path, original author(s),
license grant, selected history, dependencies and fixture rights,
adaptation summary, local destination path, correctness evidence,
performance evidence and upstream contribution disposition. Existing
ScidVault code needs no new import notice but retain original attribution.
Mark each candidate as reused/adapted/already covered/rejected/permission
pending/deferred; record why. Never require copying merely to satisfy
a reuse quota. Report uncovered essential functionality before entering
any clean-room or original-research stage.

Current implementation and evidence: docs/qualification/scid5-v02-physical-checkpoint.md.
