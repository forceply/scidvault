#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
count="${1:?corpus tier}"
case "$count" in 1000|25000|100000|1000000) ;; *) exit 2 ;; esac
work="$(mktemp -d "${RUNNER_TEMP}/si5-scale.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
oracle=4a0d935680980ef135db089d7292bac18f76b1ca
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$oracle"
git -C "$work/scid" checkout --detach FETCH_HEAD
test "$(git -C "$work/scid" rev-parse HEAD)" = "$oracle"
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; echo "$oracle"; git rev-parse HEAD; } > evidence/environment.txt
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
cargo build --release --locked --example scid5_research --example scid5_read_bench
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
# The same public CC0 Lichess archive used by the existing ecosystem
# benchmark. Unlike the SI4 projection, retain the original Site URLs.
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2015-11.pgn.zst -o "$work/source.zst"
printf '%s  %s\n' ae64086175cb8b041743572c3694fd9fdd7410a54251b3b112f865ca53279141 "$work/source.zst" | sha256sum -c -
zstd -dc "$work/source.zst" | "$py" scripts/scid5/scale_prefix.py "$work/input.pgn" evidence/input-projection.json --count "$count"
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" create "$work/input.pgn" "$work/corpus.si5" SCID5 | tee evidence/import.txt
test "$(tail -1 evidence/import.txt)" = "$count"
sha256sum "$work/corpus".{si5,sn5,sg5} > "$work/before.sha256"
sed "s|$work/||" "$work/before.sha256" > evidence/source.sha256
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" export "$work/corpus.si5" "$work/oracle.pgn" SCID5
# No entire-corpus native TSV retained; stream exact per-game comparison.
"$root/target/release/examples/scid5_research" "$work/corpus.si5" | "$py" scripts/scid5/compare.py /dev/stdin "$work/oracle.pgn" --extended --output evidence/reopen-parity.json
"$py" -c 'import json,sys; assert json.load(open(sys.argv[1]))["counts"]["records"]==int(sys.argv[2])' evidence/reopen-parity.json "$count"
# Separate complete owned-tree comparison, using the same independently
# reopened official PGN, with typed metadata parity checked by the reader.
"$root/target/release/examples/scid5_research" --owned "$work/corpus.si5" | "$py" scripts/scid5/compare.py /dev/stdin "$work/oracle.pgn" --extended --owned --output evidence/owned-reopen-parity.json
"$py" -c 'import json,sys; a,b=[json.load(open(p))["counts"] for p in sys.argv[1:]]; assert a==b,(a,b)' evidence/reopen-parity.json evidence/owned-reopen-parity.json
sha256sum -c "$work/before.sha256"
# Only after exact independent comparison: time native open, headers and
# validated full traversal. Do not time the PGN oracle/export.
"$py" scripts/scid5/scale_timing.py "$root/target/release/examples/scid5_read_bench" "$work/corpus.si5" evidence/reopen-parity.json evidence/timings.json
sha256sum -c "$work/before.sha256"
