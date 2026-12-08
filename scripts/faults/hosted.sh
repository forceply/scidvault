#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP}/scid-writer-faults.XXXXXX")"
mkdir -p evidence "$work/limited"
mounted=no
cleanup(){
    if [[ "$mounted" == yes ]]; then sudo umount "$work/limited"; fi
    rm -rf "$work"
}
trap cleanup EXIT
cargo build --release --locked --manifest-path qualification/logical-writer/Cargo.toml
writer="$root/qualification/logical-writer/target/release/scidvault-logical-writer-qualification"
python3 - "$work/input.jsonl" <<'PY'
import json,sys
from pathlib import Path
header={"White":"Alpha","Black":"Beta","Event":"Fault fixture","Site":"Test","Round":"1","Date":[2024,1,1],"Result":"*","tags":{}}
g={"header":header,"fen":None,"line":{"initial":["x"*100000],"moves":[]}}
with Path(sys.argv[1]).open("w") as f:
    for _ in range(32):f.write(json.dumps(g)+"\n")
PY
sha256sum "$work/input.jsonl" > "$work/input.sha256"
sudo mount -t tmpfs -o size=1m,mode=1777 tmpfs "$work/limited"
mounted=yes
mkdir "$work/limited/existing"
printf 'original\n' > "$work/limited/existing/keep"
if "$writer" "$work/input.jsonl" "$work/limited/new" > evidence/storage-full.log 2>&1; then
    echo "unexpected success on 1 MiB filesystem"; exit 1
fi
grep -Ei 'No space left on device|storage full|disk full|os error 28' evidence/storage-full.log
test ! -e "$work/limited/new"
test "$(find "$work/limited" -mindepth 1 -maxdepth 1 -printf '%f\n')" = existing
test "$(cat "$work/limited/existing/keep")" = original
sha256sum -c "$work/input.sha256"
printf '{"status":"passed","capacity_bytes":1048576,"records_requested":32,"source_unchanged":true,"destination_absent":true,"unrelated_destination_preserved":true}\n' > evidence/storage-full.json
