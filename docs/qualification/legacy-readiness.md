# SCID3/4 release-focused qualification

Owner decision: v0.1.0 requires complete SCID3 read and SCID4 read/create.
SCID5 is excluded; retain prior research and independent future gates.

## Outstanding independent failure
Run 48007857750 passed authored and 1,000 generated logical creation and
independent reopen, raw index/header parity, 20-query membership and
witness qualification, and 1,339 historical physical reconstruction.
Held-out 2,000 physical trees passed, but the owned logical comparison
failed at record 0 on a roster field. The shared header projection maps
both empty and '?' native names to Missing; the owned diagnostic emits
'?' for that fact. The logical comparison now explicitly compares those
two spellings as Missing and counts differences; the physical comparison
remains exact. This is a hypothesis until requalification demonstrates
the actual difference. No other names are normalized.

## Legacy text
Explicit database-wide UTF-8 (strict default), ISO-8859-1 and Windows-1252
interpretation. No per-string guesses, no replacement characters;
undefined Windows-1252 bytes remain undecodable. Raw namebase remains
unchanged, decoded non-ASCII names are prepared once with a separate
budget; header view, postings, name resolution, owned comments/tags and
annotation search use the same encoding. Owned records carry explicit
legacy encoding provenance. Latin1 can decode all 1,339 historical
upstream fixture records (strict UTF8 stopped after 33; Windows-1252
after 76). This does not prove original intended encoding. Synthetic
native fixture tests verify exact interpretation and matching for names,
comments and extra tags, including byte 0x80 under the two legacy
encodings and deliberately differing valid UTF8 byte sequences.
Current choice is explicit; other encodings or malformed/mixed databases
remain a coverage concern. No auto-detection claim.

## Actual historical producer
Pinned official SCID 3.6.27 (October 2008), commit
44da7c61cdf1bb32c6557d1f35009d70fa5257af. Its src/common.h declares
format version 300 and src/index.h declares .si3/46-byte rows.
Hosted-only historical pgnscid creates actual SI3 databases. Modern
official SCID supports old rows read-only through its SCID4 codec;
byte-identical alias copies supply the suffix it expects. Compare
physical and owned trees, opening rows/statistics, source immutability.
Historical oracle build and real-format conformance not yet passed.

## Native ranked collection
ChessDB owns all sort keys, cursor validation and final ordered page
contract. ScidVault owns bounded contiguous top-k heap collection;
count-only skips sort key evaluation. All seven non-ID sorts implemented
for queries and opening rows; existing ID fast path unchanged. 307-row
synthetic test compares every page to the shared collector, including
missing/tied ratings, partial dates, exact counts and cursor continuation.
No large-corpus performance acceptance yet.

## Subsequent findings and repairs
Run 48010276484 established the original logical name discrepancy:
all 2,000 held-out games differed only in the physical spelling of Missing.
Full logical driver, opening, membership and occurrence parity passed.
Fresh writer input and independent reopen trees also passed. The overall
run failed on the derived game-date field: the source PGN has UTCDate
but no Date, and official SCID promotes complete UTCDate during PGN import
(verified original record 25,001 and official pgnparse.h). Explicit
test-only held-out import policy now matches this behavior and retains
the original UTCDate extra tag. No date inference in production writer;
raw physical summary comparison remains exact. Requalification pending.

Historical producer run 48010276560 failed to compile stored.cpp because
the 2008 build required Tcl headers. Use pkg-config Tcl includes and
TCL_ONLY for the hosted historical executable; do not treat this as a
codec failure or a successful historical run.

The initial heap ranked-collection experiment was slower on several
sort modes. Caching the worst key and skipping unrequested count work
removed the local regression: all 14 paired first/resumed workloads
were faster than the reference collector (1.069x to 1.221x).
Raw results in ranked-page-local-1339.json and
ranked-page-optimized-local-1339.json. Larger hosted evidence pending.

Staged writer reads back companion sizes, index header, all record
locations/block boundaries and name IDs, and compares the namebase bytes.
It verifies structure, not full semantic equality or a cryptographic
body digest. Ten injected StorageFull boundaries, late cancellation,
concurrent destination collision and staged body truncation pass.
Separate hosted bounded-filesystem storage exhaustion test is added;
not yet executed. Abrupt process/power loss and directory durability
are still separate acceptance work.

## Passed historical and current-format qualification
Historical run 48011189999 passed the authentic SCID 3.6.27 producer,
physical and logical parity and opening parity for 1,005 records,
241,448 moves, 51,888 variations, 177,240 comments and 184,205 NAGs.
Evidence is retained in evidence/48011189999. This demonstrates genuine
version-300 compatibility on these corpora, not every historical database.

Independent SCID4 run 48011190069 passed, including the 2,000-record
held-out logical export after explicitly matching the oracle's PGN UTCDate
import policy (all 2,000 promoted dates recorded in the evidence).
Native writer does not infer dates. The authored, generated and held-out
logical writer corpora total 3,005 games and 377,054 moves.
Six-platform runtime run 48011190004 passed at revision 9353151.
Actual 1 MiB filesystem exhaustion run 48011190245 passed: original
source and unrelated destination unchanged, new destination absent.
This is not power-loss or durable directory-entry qualification.

## Retained memory and in-record cancellation
The raw input limit and the retained expanded namebase limit are separately
enforced. Front-coded arena growth and span allocation obey the retained
budget; legacy decoded names share that budget. A highly compressed test
fixture rejects excessive expansion. Cancelable physical and annotated
traversals now stop inside records and propagate cancellation to logical
reading, opening and search, while the noncancelable specialization has
no polling. Provisional results must be discarded on cancellation.
Local locked library tests: 48 passed, two external fixtures ignored;
all-target Clippy passed.

Local independently rebuilt A/A2/B diagnostic against 671c572 on the
1,339-game historical fixture (same exact output and search checksums):
paired median B/A ratios physical scan 0.9847, windowed scan 1.0115,
automatic exact search 0.9949, native specialized 0.9842, forced shared
0.9679; zero search allocations. A/A2 controls retained. Small,
single-machine diagnostic only: no full performance gate or general
speedup claim. First comparison build was discarded because shared Cargo
target reuse produced identical binaries. Fresh target candidate rebuild
verified distinct binaries. Full data in
docs/benchmarks/evidence/legacy-revision-paired-1339.json.
Ranked larger-corpus workflow 48011190082 was still pending at recording.

## Completed independent gates at 9353151

- Historical SCID3 48011189999: actual 3.6.27-produced version-300
  databases; 5 authored and 1,000 rich records; independent physical,
  logical-tree and opening statistics comparisons passed. 241,448 moves,
  51,888 variations, 177,240 comments and 184,205 NAGs across both fixtures.
- SCID4 48011190069: authored, rich and held-out 3,005 records passed
  fresh logical creation, independent reopen, index-summary and header
  parity. Missing-name spelling differs in 2,000 records and is explicitly
  accounted for; raw physical read remains exact. Separate upstream
  1,339-game physical reconstruction, search/annotation membership,
  occurrence and opening comparisons passed.
- Storage exhaustion 48011190245: actual 1 MiB tmpfs, 32 requested
  records, failed with ENOSPC, original input unchanged, no new
  destination, unrelated existing directory preserved.
- Six platform runtime 48011190004: Linux, macOS and Windows on x64/ARM64
  passed. Evidence for prior gates retained in evidence/<run-id>.

## Resource and cancellation corrections

Budget expanded front-coded name storage and actual span/arena capacity;
legacy decoded text cache shares the retained-name budget. The compressed
file input has a separate cap. A small high-prefix corpus tests expansion
beyond that cap. Bounded cancellation now interrupts physical traversal
after at most a short opcode/byte interval, even when an exact-position
match has already been found or reference replay no longer observes
positions. Annotation tails poll separately. Uncancelled scans use a
const-specialized path with polling removed. Cancellation is returned as
a cancellation error, not corruption; scratch is reusable afterward.
48 local tests pass, 2 external fixture tests remain opt-in. Clippy passes.

## Cross-platform interchange

New workflow builds a lawful shared authored/rich logical input, creates
SI4 triples independently on all six native targets and reads each
producer's artifacts on every target. It also transfers two actual
historical SI3 triples produced and independently qualified by the 2008
oracle. The aggregate gate compares exact physical fingerprints and
logical-record/opening diagnostics across readers and producers, with
pre/post source fingerprints. 36 SCID4 producer/consumer pairs (72
database checks) and 12 SCID3 checks are required. This is a new workflow,
not a passed gate until receipts are inspected.
