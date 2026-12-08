#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
count="${1:?capacity tier}"
case "$count" in 5000000|10000000) ;; *) exit 2 ;; esac
work="$(mktemp -d "${RUNNER_TEMP}/si5-capacity.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
oracle=4a0d935680980ef135db089d7292bac18f76b1ca
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$oracle"
git -C "$work/scid" checkout --detach FETCH_HEAD
test "$(git -C "$work/scid" rev-parse HEAD)" = "$oracle"
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; df -h "$work"; echo "$oracle"; git rev-parse HEAD; } > evidence/environment.txt
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
cargo build --release --locked --example scid5_research --example scid5_read_bench
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
python3 - "$count" <<'PY' > evidence/archives.tsv
import json,sys
j=json.load(open("scripts/scale/large-corpus-sources.json"))
for s in j["source_order"][:j["tiers"][sys.argv[1]]]:
    print(s["month"], s["sha256"], sep="\t")
PY
(
    while IFS=$'\t' read -r month sha; do
        curl --fail --location --retry 3 "https://database.lichess.org/standard/lichess_db_standard_rated_$month.pgn.zst" -o "$work/source.zst"
        printf '%s  %s\n' "$sha" "$work/source.zst" | sha256sum -c - >&2
        zstd -dc "$work/source.zst"
        rm "$work/source.zst"
    done < evidence/archives.tsv
) | "$py" scripts/scid5/capacity_import.py "$work/build/scid" "$root/scripts/conformance/oracle.tcl" "$work/corpus.si5" "$work" evidence/input-projection.json --count "$count"
echo "capacity import complete; hashing native companions"
sha256sum "$work/corpus".{si5,sn5,sg5} > "$work/before.sha256"
sed "s|$work/||" "$work/before.sha256" > evidence/source.sha256
wc -c "$work/corpus".{si5,sn5,sg5} > evidence/native-sizes.txt
df -h "$work" >> evidence/environment.txt
# Stream independent producer export through a FIFO, never allocate a
# second multi-gigabyte PGN. Both process statuses are mandatory.
mkfifo "$work/oracle.pgn"
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" export "$work/corpus.si5" "$work/oracle.pgn" SCID5 > evidence/oracle-count.txt &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$work"' EXIT
export SCID5_LARGE_CORPUS=1
"$root/target/release/examples/scid5_research" "$work/corpus.si5" | "$py" scripts/scid5/compare.py /dev/stdin "$work/oracle.pgn" --extended --progress-every 100000 --output evidence/reopen-parity.json
wait "$pid"
trap 'rm -rf "$work"' EXIT
test "$(tail -1 evidence/oracle-count.txt)" = "$count"
"$py" -c 'import json,sys; assert json.load(open(sys.argv[1]))["counts"]["records"]==int(sys.argv[2])' evidence/reopen-parity.json "$count"
sha256sum -c "$work/before.sha256"
"$py" scripts/scid5/scale_timing.py "$root/target/release/examples/scid5_read_bench" "$work/corpus.si5" evidence/reopen-parity.json evidence/timings.json
sha256sum -c "$work/before.sha256"
