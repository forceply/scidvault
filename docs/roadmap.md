# Roadmap

## v0.1.0 — complete SCID3/4 foundation

Owner decision (2026-12-08): SCID5 read and write are deferred. The initial
release must qualify SCID3 reading, SCID4 reading and SCID4 fresh creation,
not partial support for additional generations. Existing-database mutation
and compaction are out of scope.

1. Finish native format fidelity, legacy encoding policy, actual historical
   SCID3 fixtures, robust annotations, logical records and verified export.
2. Complete common ChessDB profiles, native query execution, ranked paging,
   occurrence and opening statistics, bounded resources and cancellation.
3. Execute independent cross-reader/writer conformance, fault tests,
   six-platform runtime/interchange, matched corpus performance and
   paired regression gates. Maintain permanent Brett and ForcePly baselines.
4. Complete package/CLI, downstream PlyBridge and BlindBase handoff,
   independent review and explicit owner acceptance before publication.

No partial release claims or regression waivers. Continue with the pinned
ChessDB candidate until the owner announces the official new release.

## v0.2.0 — complete SCID5 read (proposed, WIP)

Owner direction 2026-12-08: permissive-first reuse and polish. See
[the source audit](research/scid5-permissive-first.md) and OpenSpec
change add-scid5-read-support on its isolated development branch.
No partial read release, no new hard reverse engineering without
approval. The accepted v0.1.0 release takes precedence.

## Subsequent versions (order, not promised version numbers)

- SCID5 complete fresh creation: separate acceptance gate, all representable
  logical records, native companion creation, explicit loss receipts, fault
  recovery and independent reopen. No SI4 intermediary.
- Existing-database mutation/deletion/compaction: separate crash-safe design.

SCID5 research is retained at adeb387 and its
[disposition](qualification/scid5-disposition.md); its workflow is manual
only. Neither read nor write is a v0.1.0 capability. Prepare independent
OpenSpec changes for each when the milestone is activated. No automatic
publication.

## Mandatory gates

Use recovered ForcePly qualification infrastructure, strict OpenSpec,
lawful versioned corpora, independent logical oracles, permanent equivalent
Brett comparisons, cross-format workloads, paired regression gates and
private local qualification. Every applicable gate must be executed and
inspected before external review. No archive/publication before acceptance.
