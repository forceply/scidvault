#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP:?}/writer-regression.XXXXXX")"
trap 'git worktree remove --force "$work/base" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir -p evidence
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
base=7fddfa3f5f80b352dd4bec0cade137cabcdef941
writer=4a0d935680980ef135db089d7292bac18f76b1ca
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; printf 'baseline=%s\noracle=%s\n' "$base" "$writer"; git rev-parse HEAD; } > evidence/environment.txt
git fetch --depth=1 origin "$base"
git worktree add --detach "$work/base" "$base"
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$writer"
git -C "$work/scid" checkout --detach FETCH_HEAD
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
CARGO_TARGET_DIR="$work/base-target" cargo build --release --locked --manifest-path "$work/base/Cargo.toml" --example native_copy_bench
CARGO_TARGET_DIR="$work/control-target" cargo build --release --locked --manifest-path "$work/base/Cargo.toml" --example native_copy_bench
CARGO_TARGET_DIR="$work/candidate-target" cargo build --release --locked --example native_copy_bench
python3 -m venv "$work/venv"
py="$work/venv/bin/python"
"$py" -m pip install --disable-pip-version-check chess==1.11.2
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst -o "$work/source.zst"
printf '%s  %s\n' aa40b3671fa3cf1072eb182892cd90b0e1e003a4a5943492f64b77e7f3fd1635 "$work/source.zst" | sha256sum -c -
# Use the same public source prefix and projection as the capacity tests.
zstd -dc "$work/source.zst" | python3 scripts/scale/project_corpus.py "$work/plain.pgn" evidence/corpus-projection.json --count 25000
"$py" scripts/conformance/generate_rich.py "$work/rich.pgn" --count 1000
for label in plain rich; do
  count=25000
  if [[ "$label" == rich ]]; then count=1000; fi
  sha256sum "$work/$label.pgn" | sed "s|$work/||" > "evidence/$label-input.sha256"
  "$work/build/scid" scripts/conformance/oracle.tcl create "$work/$label.pgn" "$work/$label.si4" > "evidence/$label-import.txt"
  test "$(tail -1 "evidence/$label-import.txt")" = "$count"
  "$py" scripts/comparison/writer_regression.py --source "$work/$label.si4" --count "$count" --baseline "$work/base-target/release/examples/native_copy_bench" --baseline-control "$work/control-target/release/examples/native_copy_bench" --candidate "$work/candidate-target/release/examples/native_copy_bench" --output "evidence/$label-paired.json"
done
