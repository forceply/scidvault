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
