# ScidVault native performance convergence — independent interim engineering acceptance

## Mission and authority

Independently assess Agent 4's native-performance research, not a final publication candidate. Decide which experiments may be retained for further consolidation, which must be withdrawn/remediated, and what evidence remains necessary to establish genuinely equivalent competitive performance. Do not implement fixes yourself or approve production publication.

Authoritative assignment: https://github.com/forceply/scidvault/issues/2 (read full body and newest comments, including updates after this snapshot). Read the relevant replay/execution/native access tasks in https://github.com/forceply/plybyte/tree/f8984398fc78f1a658f95dd29f99bf8b50130d6d/openspec/changes/compact-native-index-and-replay and accepted ScidVault Room 2 requirements and Phase 1/2 qualification ledgers.

## Environment and clean-room boundary

- aiserver via SentinelX, operating user debian; forceply/scidvault.
- Use a new reviewer worktree/branch, not Agent 4's active worktree. Inspect exact immutable commits, not the moving branch tip. Use public GitHub Actions for substantial builds/tests only when a specific evidence gap requires them. Do not consume duplicate jobs or private corpora.
- Never access Room 1, comparator implementation or restricted artifacts, even if public. Only authorized Room 2 requirements, driver source, public interfaces, sanitized black-box evidence. Approved isolated comparator harness/operator only. Do not inspect comparator build logs, source, or implementation-derived artifacts. Preserve established clean-room and custody constraints.
- No production merge, publish, storage migration, public API changes or unilateral gate waiver.

## Immutable review arms

- Published ScidVault 0.2.0: 689aedfc2c05d72fe569c0195e309b586d9c8fd4, ChessDB/Exec/Conformance 0.4.0, GigaChess 0.5.1.
- Interim consolidated driver source: f70e96388639a97e83a56304c08bdaac45a13283, tree b0bca194dc078f09b03cd1837203e0917031b271. Dossier snapshot 4e16c2dfb8decdab1acf94a5292d5957f99e3a16, library source identical. Read docs/research/native-convergence-20261214/checkpoint-*.json and original accepted Phase 2 qualification docs.
- Borrowed word-only mainline: 25d475d809eea3b703aedfe6acebbb226d38526c; paired runner a74432c9acd7c05e0af611185c1df702391d55d7.
- Metadata count: 06e49e1f73310211f01681fbc6dfbc7ea5c25bce; date field specialization 48dfd47c4a446e583542de76d031acd5ab4a4a86.
- Native staged-vs-direct diagnostic: 03e8582c44a6f266718da2199319fe808913d609.
- Withdrawn exact count: 2c7d003acb6e8893378f5a1556a6cbf22235325e; adverse cumulative arm 9d72e6cd4d51707086e5f50c16a42eff96ccf1b3.
- Separately isolated, unaccepted opening-membership candidate: c209d7e6a0594989966159ba8787d56b0683dc72. Do not treat this as part of f70e963.

## Required independent review

1. Verify baseline ancestry, exact source and tree identity, registry lock checksums, source-only diffs and actual public API behavior; prove that evidence-only commits do not change library sources. Verify provenance independently. Review dependencies separately: ChessDB research 0c993c1b63f74113b42f4362b8f23f91163e34bc and typed material adapter 62bbc4c93d55bd08252631bb78d9803bc7bbfa71 (Agent 2 issue https://github.com/forceply/chessdb/issues/4); GigaChess diagnostic 471b176b758e68e63864be7d520d960a479e86ea (Agent 1 issue https://github.com/itshak/gigachess-rs/issues/48). Do not import upstream experimental source until authorized clean-room disposition; the GigaChess enabled primitive gate remains HOLD and upstream declared public comparator architecture exposure. If not authorized to adjudicate provenance, record required independent authority rather than inspecting prohibited materials.

2. Review every retained, rejected and pending change. Verify exact query shape and fallback; native metadata missing/negation/date validation, deleted records, Unicode name semantics; preserved full checked move, variation and annotation validation, custom FEN/Chess960, EP/castling/promotion, cancellation and corrupt suffix behavior. Check snapshot certification and prefix shortcuts, immutable companion identity, ordered IDs/pages/witnesses, opening continuation/aggregation and prepared behavior. Review the opening-only candidate separately, including whether changed cancellation/error precedence or suffix validation is observable.

3. Audit raw sanitized artifacts and hashes, not just summaries. Evidence directory on aiserver: /home/debian/worktrees/scidvault-agent4-evidence (access approved JSON/TSV/receipt files only). Recover exact GH run, artifact IDs, source/binary/corpus identities, all raw block rows and parity digests. Independently recompute paired medians, p95 and bootstrap CIs, A/A2 drift; verify randomized blocks, setup, warm/cold scope, all semantic fingerprints, missing/failed jobs. Key runs: 49371961960 (published projection-only official comparator), 49372529241 (A/A2/A), 49372686811 (moves2), 49378034150 (metadata), 49379559871 (staging), 49381035486 (withdrawn exact diagnostic), 49388197952 (date recovery), 49388297659 (adverse cumulative), 49390053483 (post-withdrawal), 49391209818 and 49391215097 (isolated opening test/30-block screen, pending at handoff). Verify current actual conclusions. No cross-run absolute latency comparisons; use within-run ratios. No waiver for small statistically adverse controls or A/A2 drift. The 25K owned projection adverse control, post-withdrawal rich opening count/stats/first/date+opening residual regressions and macOS ARM cancellations remain open. Explicitly distinguish semantic fingerprints from a complete ordered membership audit.

4. Evaluate direct native replay vs staging. Published direct native traversal is retained; staged/direct paired ratio 1.537480 on 25K and 1.044653 rich. These native-only diagnostics neither prove equivalence to official SCID nor isolate all legal-admission/transition/branch costs. Verify same checked scope and direct/staged membership identities, RSS, staging capacity; require validation/admission-inclusive vs prevalidated measurements and cold/warm separately. Preserve no new format/sidecar, Board96 and moves2 contracts.

5. Identify missing acceptance evidence: matched official native SCID search (approved independent comparator operator; same active game universe, corpus hash, semantics, ordered output, validation scope, thread count, initialization, cold/warm; non-equivalent cells separate); 100K/1M and applicable 5M/10M qualification after small tiers; complete ordered IDs, pages/resume, witnesses, rich variations, annotation, custom positions, root/early/late/rare/absent, material/pawn/fragment/mirror/Boolean/temporal/persistence, explorer aggregate/ranked/prepared and one/four-worker. Verify native SI3/4/5 read, SI4 export, public API/Conformance and six-platform/MSRV/fuzz/corruption/cancellation. Do not reopen already accepted Phase 1/2 research without concrete evidence. Do not claim overall competitive parity or production readiness from these results.

## Required deliverable

Return ACCEPT / HOLD / REJECT per experiment (moves2, metadata, date specialization, direct/staged decision, withdrawn exact count, isolated opening count), consolidated source, shared dependency provenance eligibility separately, and overall release/competitive readiness separately. Cite exact revision, path/line and run/artifact for every finding. Classify blockers by severity and specify the smallest independently verifiable remediation and acceptance test. Include a full evidence manifest and list of any unavailable evidence, uncertain assumptions or runner cancellations. State which experiments can be accepted independently and which cannot; no blanket waivers or implementation changes. Post a signed-off reviewer report to a separate reviewer branch and summarize on issue #2. Do not merge or publish.
