#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP:?}/scidvspc-oracle.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
url=https://downloads.sourceforge.net/project/scidvspc/source/scid_vs_pc-4.27.tgz
digest=696375c38e9d396ed53000acf21baf52c002b64de08084ba059e7504cf64f953
{ printf 'url=%s\nsha256=%s\n' "$url" "$digest"; git rev-parse HEAD; rustc -vV; g++ --version; } > evidence/environment.txt
curl --fail --location --retry 3 "$url" -o "$work/source.tgz"
printf '%s  %s\n' "$digest" "$work/source.tgz" | sha256sum -c -
tar -xzf "$work/source.tgz" -C "$work"
oracle="$work/scid_vs_pc-4.27"
(cd "$oracle" && ./configure && make -j2 pgnscid tcscid)
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
cargo build --release --locked --example native_conformance --example driver_conformance --example native_copy_bench
python3 -m venv "$work/venv"
py="$work/venv/bin/python"
"$py" -m pip install --disable-pip-version-check chess==1.11.2
"$py" scripts/conformance/generate_rich.py "$work/rich.pgn" --count 1000
for label in authored rich; do
    count=1000
    input="$work/rich.pgn"
    if [[ "$label" == authored ]]; then count=5; input="$root/scripts/conformance/fixtures/annotated.pgn"; fi
    "$oracle/pgnscid" "$input" "$work/$label"
    sha256sum "$work/$label".{si4,sn4,sg4} > "$work/$label-before.sha256"
    "$oracle/tcscid" "$root/scripts/scidvspc/export.tcl" "$work/$label.si4" "$work/$label-oracle.pgn" "$count"
    "$root/target/release/examples/native_conformance" inspect "$work/$label.si4" > "$work/$label-physical.tsv"
    "$root/target/release/examples/driver_conformance" records "$work/$label.si4" > "$work/$label-logical.tsv"
    "$py" scripts/conformance/compare_pgn.py "$work/$label-physical.tsv" "$work/$label-oracle.pgn" --count "$count" --output "evidence/$label-physical.json"
    "$py" scripts/conformance/compare_pgn.py "$work/$label-logical.tsv" "$work/$label-oracle.pgn" --logical-names --count "$count" --output "evidence/$label-logical.json"
    "$root/target/release/examples/native_copy_bench" "$work/$label.si4" "$work/$label-copy" > "evidence/$label-copy.json"
    sha256sum "$work/$label-copy/database".{si4,sn4,sg4} > "$work/$label-copy-before.sha256"
    "$oracle/tcscid" "$root/scripts/scidvspc/export.tcl" "$work/$label-copy/database.si4" "$work/$label-copy-oracle.pgn" "$count"
    "$root/target/release/examples/driver_conformance" records "$work/$label-copy/database.si4" > "$work/$label-copy-logical.tsv"
    "$py" scripts/conformance/compare_pgn.py "$work/$label-copy-logical.tsv" "$work/$label-copy-oracle.pgn" --logical-names --count "$count" --output "evidence/$label-copy-logical.json"
    # Compare independently exported canonical trees and all headers as well
    # as the native reader's own inventory. Only established normalizations.
    "$py" - "$work/$label-oracle.pgn" "$work/$label-copy-oracle.pgn" "$count" "evidence/$label-cross-copy.json" <<'PY'
import itertools,json,sys
from pathlib import Path
sys.path.insert(0,"scripts/comparison")
from writer_compare import semantic_rows
a,b,n,out=sys.argv[1:]; count=0
for x,y in itertools.zip_longest(semantic_rows(Path(a)),semantic_rows(Path(b))):
    assert x==y,f"cross-copy difference at record {count}"
    count+=1
assert count==int(n)
Path(out).write_text(json.dumps({"records":count,"equal":True},indent=2)+"\n")
PY
    sha256sum -c "$work/$label-before.sha256"
    sha256sum -c "$work/$label-copy-before.sha256"
    sed "s|$work/||" "$work/$label-before.sha256" > "evidence/$label-source.sha256"
    sed "s|$work/||" "$work/$label-copy-before.sha256" > "evidence/$label-copy.sha256"
done
