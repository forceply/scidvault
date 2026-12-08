#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP:?}/resource-comparison.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; git rev-parse HEAD; } > evidence/environment.txt
writer=e962e4dabd40cf40119e70092c14e9a505e57f3a
git init -q "$work/scidtopgn"
git -C "$work/scidtopgn" fetch --depth=1 https://github.com/intermezzo-chess/scidtopgn.git "$writer"
git -C "$work/scidtopgn" checkout --detach FETCH_HEAD
printf '%s\n' "$writer" > evidence/writer-revision.txt
(cd "$work/scidtopgn" && cargo build --release --locked -p scidtopgn-cli)
cargo build --release --locked --example parallel_resource_bench
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst -o "$work/source.zst"
printf '%s  %s\n' aa40b3671fa3cf1072eb182892cd90b0e1e003a4a5943492f64b77e7f3fd1635 "$work/source.zst" | sha256sum -c -
zstd -dc "$work/source.zst" | python3 scripts/scale/project_corpus.py "$work/source.pgn" evidence/corpus-projection.json --count 100000
"$work/scidtopgn/target/release/scidtopgn" import "$work/source.pgn" -o "$work/corpus" --on-error=abort > evidence/import.txt 2>&1
"$work/scidtopgn/target/release/scidtopgn" "$work/corpus" --count >> evidence/import.txt
test "$(tail -1 evidence/import.txt)" = "100000 games"
python3 scripts/comparison/resource_compare.py --database "$work/corpus.si4" --binary "$root/target/release/examples/parallel_resource_bench" --output evidence/resources-100000.json
