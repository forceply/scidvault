#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP:?}/writer-comparison.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; git rev-parse HEAD; } > evidence/environment.txt
fetch(){
  git init -q "$3"
  git -C "$3" fetch --depth=1 "https://github.com/$1.git" "$2"
  git -C "$3" checkout -q --detach FETCH_HEAD
  test "$(git -C "$3" rev-parse HEAD)" = "$2"
  printf '%s %s\n' "$1" "$2" >> evidence/reference-revisions.txt
}
fetch benini/scid 4a0d935680980ef135db089d7292bac18f76b1ca "$work/scid"
fetch Lakis01/Brett 61cf21fa7f9a05f7031df5287e20b04741d9a7be "$work/brett"
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
cp scripts/comparison/brett_copy.rs "$work/brett/examples/scidvault_copy.rs"
(cd "$work/brett" && cargo build --release --locked --example scidvault_copy)
cargo build --release --locked --example native_copy_bench
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check 'chess==1.11.2'
py="$work/venv/bin/python"
"$py" scripts/comparison/writer_oracle_test.py
oracle="$work/build/scid"
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst -o "$work/source.zst"
printf '%s  %s\n' aa40b3671fa3cf1072eb182892cd90b0e1e003a4a5943492f64b77e7f3fd1635 "$work/source.zst" | sha256sum -c -
zstd -dc "$work/source.zst" > "$work/source.pgn"
python3 - "$work/source.pgn" "$work/plain.pgn" <<'PY'
import sys
n=0
with open(sys.argv[1],"rb") as f,open(sys.argv[2],"wb") as out:
    for line in f:
        if line.startswith(b'[Event "'):n+=1
        if n>1000:break
        if n:out.write(line)
assert n>1000
PY
"$py" scripts/conformance/generate_rich.py "$work/rich.pgn" --count 1000
# The larger plain tier shares the same pinned source prefix; retain
# the two prior 1k qualification workloads and extend with 25k.
python3 - "$work/source.pgn" "$work/plain25k.pgn" <<'PY25'
import sys
n=0
with open(sys.argv[1],"rb") as f,open(sys.argv[2],"wb") as out:
    for line in f:
        if line.startswith(b'[Event "'):n+=1
        if n>25000:break
        if n:out.write(line)
assert n>25000
PY25
for label in plain rich plain25k; do
  count=1000; pairs=7
  if [[ "$label" == plain25k ]]; then count=25000; pairs=5; fi
  sha256sum "$work/$label.pgn" | sed "s|$work/||" > "evidence/$label-input.sha256"
  "$oracle" scripts/conformance/oracle.tcl create "$work/$label.pgn" "$work/$label.si4"
  "$py" scripts/comparison/writer_compare.py --source "$work/$label.si4" --count "$count" --pairs "$pairs" --oracle "$oracle" --tcl "$root/scripts/conformance/oracle.tcl" --native "$root/target/release/examples/native_copy_bench" --brett "$work/brett/target/release/examples/scidvault_copy" --output "evidence/$label-writer.json"
done
