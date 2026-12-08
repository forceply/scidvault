#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP}/si5-raw.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
revision=2d7513696a3050c78be5bfd5760c1a95ba16d2bf
git init -q "$work/scid-ts"
git -C "$work/scid-ts" fetch --depth=1 https://github.com/micaherne/scid-ts.git "$revision"
git -C "$work/scid-ts" checkout --detach FETCH_HEAD
test "$(git -C "$work/scid-ts" rev-parse HEAD)" = "$revision"
echo "$revision" > evidence/oracle-revision.txt
git rev-parse HEAD > evidence/scidvault-revision.txt
node --version > evidence/node-version.txt
(
    cd "$work/scid-ts"
    npm ci --ignore-scripts --no-audit --no-fund
    # Upstream 2d75136 omits the deleted property from IndexEntry, although
    # both codecs and the database class use it. Preserve strict failure
    # diagnostics; augment the declaration only (no executable code change).
    if ./node_modules/.bin/tsc > "$root/evidence/upstream-strict-build.log" 2>&1; then
        echo "Unexpected clean upstream typecheck; re-evaluate augmentation" >&2
        exit 1
    fi
    grep -q "deleted.*IndexEntry" "$root/evidence/upstream-strict-build.log"
    cat > src/oracle-type-augmentation.d.ts <<'TYPES'
import "./types.js";
declare module "./types.js" {
    interface IndexEntry {
        deleted: boolean;
    }
}
TYPES
    cp src/oracle-type-augmentation.d.ts "$root/evidence/oracle-type-augmentation.d.ts"
    ./node_modules/.bin/tsc
    git diff --exit-code -- src
)
# Raw rows intentionally exercise every bit, independent of game validity.
python3 - "$work/random.si5" <<'PY'
from pathlib import Path
import random
import sys
rng = random.Random(198960)
rows = bytes(56) + bytes([255]) * 56 + rng.randbytes(56 * 8192)
Path(sys.argv[1]).write_bytes(rows)
PY
oracle="$work/scid-ts/dist/codec5.js"
tool="$root/target/release/examples/scid5_research"
fixture="$root/scripts/scid5/fixtures/geometry-48130628491/geometry.si5"
for path in "$fixture" "$work/random.si5"; do
    label="$(basename "$path" .si5)"
    sha256sum "$path" > "$work/input.sha256"
    "$tool" --raw-index "$path" > "$work/$label.jsonl"
    node scripts/scid5/compare_raw_oracle.mjs "$oracle" "$path" "$work/$label.jsonl" "evidence/$label-parity.json"
    sha256sum -c "$work/input.sha256"
done

if [[ "${SCID5_RAW_BENCH:-0}" == 1 ]]; then
    lscpu > evidence/raw-bench-cpu.txt
    rustc -vV > evidence/raw-bench-rustc.txt
    python3 scripts/scid5/raw_bench.py "$root/target/release/examples/scid5_raw_bench" "$oracle" "$root/scripts/scid5/raw_bench.mjs" "$work" evidence/raw-bench.json "$fixture"
fi
