# Private local qualification (development-only)
Use a clean, exact checkout of the qualified candidate and Rust 1.97.1.
The diagnostic accepts a local SI3/SI4 index and its two original companions,
with no requirement to publish any private game or database file.
Python 3.11+ and Cargo are required; fetch the locked dependencies before
working offline. Run on your own machine, not hosted CI or an external
service. Close SCID/SCID vs. PC or use an immutable local copy: the driver
does not implement locking against external writers.

Example (replace paths locally):
```sh
python3 scripts/local/qualify.py /path/to/database.si4 \
  --encoding utf8 --memory-mib 512 --receipt /private/new-receipt.json
```
To compare with a previous receipt, add `--expected /private/old-receipt.json`
and select a new output filename. The encoding must be explicitly chosen:
utf8, latin1 or windows1252. Never infer original encoding from successful
decoding. The memory option bounds raw index and name input independently
and the retained name table; the 1 MiB game window and decoder scratch are
additional. It is not a process-wide memory cap.

The diagnostic opens sources read-only and scans all physical records
(including deleted records), validates native name references and annotated
event inventory, reports aggregate counts and undecodable text observations,
and refuses malformed/ambiguous bodies. It does not output names, moves,
comments, positions, or individual record IDs. A nonzero undecodable
count means the selected text interpretation is incomplete; physical scan
success does not imply successful owned logical conversion. The wrapper
hashes all three companions before and after and fails if any differ.
It records the private hashes, sizes, counts and timings locally. It refuses
existing output files, writes exclusively outside the checkout, and uses
owner-only POSIX permissions. On Windows choose a private directory with
appropriate ACLs. The wrapper does not upload, commit, or automatically
share any receipt. Do not include the private file, path, source hash,
corpus counts or derived fingerprints in public benchmark evidence without
explicit authorization. Share only manually reviewed, permitted aggregates.

This is a physical/inventory regression check, not an independent semantic
oracle. For local application interoperability: use an immutable copy,
open it with the installed SCID application read-only where supported,
compare game counts, selected headers, annotated variations, and opening
statistics locally, then compare the companion fingerprints again. Do not
save or repair the source, and never submit the private output to CI.
Official historical and modern SCID hosted oracles separately qualify
public/authored fixtures. Private semantic equality and installed-app
verification require the operator's independent observations.
