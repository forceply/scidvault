# Owner-directed performance program — 2026-12-09

The owner requires a two-stage program: exhaust applicable permissive
ForcePly optimizations in phase 1; independently begin clean-room
observation in parallel. After phase 1, evaluate the reviewed research
regardless of whether the C++ parity target has already been met. The performance target is at least
parity, preferably a win, against both pinned C++ implementations.
This is not authorization to waive any functional, legal or acceptance
gate. All candidate work remains isolated. Public generation dispatch,
comprehensive query/conversion coverage, stable official dependencies,
SI3/4 regressions and owner acceptance remain mandatory.

## Primary comparators

* Official SCID 5, benini/scid
  4a0d935680980ef135db089d7292bac18f76b1ca.
* QtScid, gillesmaire/mychessbaselib
  99d52203848f5829fc412c61c781212ed93e1676.
  Isolated C++ oracle only; no production source reuse without a verified
  permissive grant. Its SCID-derived decoder is not a second independent
  format authority.

Retain historical Rust, Java, libscid and Brett evidence. Defer additional
non-target performance work; Brett independent conformance remains a
mandatory existing SI4 gate. Both target arms must build, run and match
the result sink. No silently excluded C++ result. Official GPL source is
restricted to isolated executable oracles, except verified file-level MIT
grants already documented.

## Phase 1 — transferable engineering

Measure each meaningful change separately against the actual prior commit,
with independently rebuilt A/A2, same hosted runner/corpus/compiler,
randomized paired rounds, exact output, unchanged companion checksums,
median/p95/p99/RSS and binary hashes. Compare default single-worker
latency before multi-worker throughput. Compare open, first result,
whole scan and amortized preparation separately. Preserve memory caps
and cancellation. Do not use output simplification, stale cache exposure,
unvalidated index summaries, unsafe moves or implicit persistent caches
to win a benchmark.

| Technique | Source / applicability | State |
| --- | --- | --- |
| Fuse validation with native projection | Existing direct decoder; CBVault single checked traversal | 746091a; 8 SI5 oracle cases and 6 runtime platforms passed; final 1M paired tier pending |
| Bounded sequential windows, selective row reads | Existing SI3/4 native window, CBVault borrowed mapped scans, PlyByte borrowed body access | 869818e; strict CI passed; paired 48248759270 pending |
| Demand-specific checked board replay | CBVault cbvault-chess/src/decode.rs, GigaChess checked play modes | 92dcd32; tests/paired 48248994512 pending; only internal projection/word sink; ordinary queries keep full cache semantics |
| Cross-crate codegen | CBVault fat LTO, one codegen unit | ba6196d; independent profile experiment; downstream application controls final link; no panic semantic change |
| Direct borrowed move stream | PlyByte moves2; CBVault selective native move projection | Next: native first/mainline/variation profile with no owned tree allocation, exact typed facts and explicit inventory coverage |
| Remove excess per-ply state copies | CBVault branch-free mainline traversal, demand-specific sinks | Measure branch stack, parent-state copying, event traffic; prove fallback/error parity, not based on untrusted row counts |
| Compact reusable scratch and allocation reduction | CBVault reused buffers, PlyByte sparse/compact records | Measure allocation and reuse for nodes/comments/tags, native fact construction and cancellation; preserve independent owned lifetime |
| Shared checked-move validation | GigaChess / ChessDB checked move primitives and upstream codegen findings | Use one current qualified core, benchmark each dependency-only change, no copy of chess rules; coordinate if a checked transition with facts is needed |
| Header-first scalar access and name resolution | CBVault mapped scalar projections and dictionary reuse; PlyByte native postings | Preserve typed missing/undecodable facts, date/ratings/ECO, bounded name spans; repair earlier namebase open regression |
| Native exact/material/pawn/annotation query paths | Existing SCID3/4, ChessDB-exec, PlyByte summary/replay planner | SI5-specific certificates only after independent qualification; include variants, custom starts, windows, witnesses, and negative tests |
| Count-free / ranked / explorer / postings | Existing native ChessDB profiles, PlyByte separate counts and ranked pages | Qualify prepared and unprepared parity; no repeated stats on pagination |
| Bounded parallelism | CBVault and PlyByte worker admission, deterministic output | Compare 1/2/4 workers, memory/resource admission, cancellation/cleanup, same worker count against C++ |
| SI4 regression closure | Existing writer paired receipts, tail latency and allocation findings | Do not hide SI4 regressions in SI5 speedups |

The baseline's fast-mainline mode compares an official mainline-only
view with ScidVault's checked annotated traversal. Same sink output is
necessary, not sufficient to claim same validation/materialization.
Add matched demand-specific borrowed moves2/native move traversal,
owned record retrieval, fully validated tree, random read, opening and
query workloads. Separate official reader's strongest supported mode
from a stricter checked comparison. Do not relabel a full owned
materialization as a borrowed scan. Retain direct exact oracle equality
on rich, standard, malformed and Chess960 fixtures. Re-run million and
capacity gates after qualified changes, not every micro-experiment.
Keep per-job disk bounded, no external library installation on aiserver.

Phase 1 exit: all applicable techniques evaluated with accepted/rejected
receipts; one coherent winning candidate; equal-scope C++ performance
matrix, no credible regression against accepted ScidVault paths.
No target-beating assertion based solely on unmatched work, different
runner, multi-worker versus single-worker, or a warmed prepared index
versus cold unprepared reference.

## Phase 2 — independent parallel research, later implementation

Owner update 2026-12-09: observation/specification may begin immediately
in a genuinely separate research room. Research is worthwhile even if
phase 1 beats both C++ implementations. Implementation agents must not
inspect restricted source, raw source-bearing traces, unreviewed research
notes or research-room conversations. Do not put restricted source or
raw notes in the shared production repo, project knowledge, or shared
implementation filesystem. Build external comparators only on hosted
CI or separately authorized isolated research infrastructure. The
research agent may retain private evidence in its own isolated environment;
only a separately reviewed, frozen fact-only handoff crosses the barrier.

Freeze the phase 1 candidate before integrating research-inspired changes.
Prioritize measured remaining gaps and independently test plausible
additional wins even where already faster. Do not assume every upstream
technique is suitable for the Board96/moves2 contract. Prefer verified
permissive sources or a grant for any actual source reuse.

Adapt CBVault's two-room procedure, strengthening separation for
performance work:

1. **Observation/specification room:** a separate agent/environment may
   profile pinned external executables and inspect lawfully available
   source. Record measured public behavior, wire-format facts, observable
   contracts, complexity and resource constraints, and independent input/
   output probes. Private source notes and profiling traces containing
   source expression remain outside the implementation environment.
2. **Hygiene and freeze:** independent lead reviews a fact-only spec.
   Reject source excerpts, translations, pseudocode transcriptions,
   distinctive implementation layout, internal naming and upstream
   proprietary tests. Do not communicate expressive choices as required
   algorithms. Record source license, access, authors, hashes and allowed
   artifacts. An MIT file's verified grant can permit attributed reuse;
   it is not necessary to mislabel such reuse clean-room.
3. **Implementation room:** a fresh agent, isolated checkout and access
   controls receives only the reviewed/frozen specification, lawful
   fixture data and existing MIT ScidVault/GigaChess/ChessDB code. No
   external source, source-bearing traces, oracle test source, or prior
   conversation containing restricted code. Develop original Board96/
   moves2 algorithms; preserve the contract and validate every move in
   checked modes. Do not derive a competing chess core.
4. **Independent qualification room:** a separate lead runs exact
   reference and held-out parity, malformed and variant gates, resource
   and paired latency tests, provenance review. Any feedback to the
   implementer is sanitized to behavioral counterexamples and renewed
   spec facts. No patch suggestions copied from restricted source.
5. **Enhancement:** original optimization candidates beyond the observed
   behavior remain separately qualified, including selective planning,
   cache admission, bounded parallelism and allocation improvements.
   Record both wins and rejected experiments.

This is a process design, not a claim a clean room has been executed or
a guarantee about copyright law. A fresh implementation agent and
actual separation must be established and audited before phase 2. No
unlicensed source enters production. Review uncertainties with counsel
when warranted. No merge, release or OpenSpec archival without the
normal independent and owner gates.
