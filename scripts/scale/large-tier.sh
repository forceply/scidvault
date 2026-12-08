#!/usr/bin/env bash
# Focused large-corpus capacity diagnostic, not the exhaustive million
# workload or a release gate. Independent writer and pinned source.
set -euo pipefail
root="$PWD"
n="${1:?record count}"
case "$n" in 5000000|10000000) ;; *) exit 2;; esac
work="$(mktemp -d "${RUNNER_TEMP:?}/scid-large.XXXXXX")"
trap 'git worktree remove --force "$work/baseline" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir -p evidence
base=fbe9adf128bc4a8df40c65a3f04ccc67ee93f747
writer=e962e4dabd40cf40119e70092c14e9a505e57f3a
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; df -h "$work"; printf 'baseline=%s\nwriter=%s\n' "$base" "$writer"; git rev-parse HEAD; } > evidence/environment.txt
git fetch --depth=1 origin "$base"
git worktree add --detach "$work/baseline" "$base"
git init -q "$work/scidtopgn"
git -C "$work/scidtopgn" fetch --depth=1 https://github.com/intermezzo-chess/scidtopgn.git "$writer"
git -C "$work/scidtopgn" checkout --detach FETCH_HEAD
CARGO_TARGET_DIR="$work/baseline-target" cargo build --release --locked --manifest-path "$work/baseline/Cargo.toml" --example file_backed_bench
CARGO_TARGET_DIR="$work/candidate-target" cargo build --release --locked --example file_backed_bench --example parallel_prepare_bench
(cd "$work/scidtopgn" && cargo build --release --locked -p scidtopgn-cli)
# One archive at a time. Never retain full decompressed source archives;
# concatenate checked streams, project only the requested prefix.
python3 - "$n" <<'PY' > "$work/sources.tsv"
import json,sys
j=json.load(open("scripts/scale/large-corpus-sources.json"))
for s in j["source_order"][:j["tiers"][sys.argv[1]]]:
 print(s["month"],s["sha256"],sep="\t")
PY
cp "$work/sources.tsv" evidence/archives.tsv
(
  while IFS=$'\t' read -r month sha; do
    url="https://database.lichess.org/standard/lichess_db_standard_rated_$month.pgn.zst"
    curl --fail --location --retry 3 "$url" -o "$work/source.zst"
    printf '%s  %s\n' "$sha" "$work/source.zst" | sha256sum -c - >&2
    zstd -dc "$work/source.zst"
    rm "$work/source.zst"
  done < "$work/sources.tsv"
) | python3 scripts/scale/project_corpus.py "$work/projected.pgn" evidence/corpus-projection.json --count "$n"
sha256sum "$work/projected.pgn" | sed "s|$work/||" > evidence/input.sha256
df -h "$work" >> evidence/environment.txt
# Independent strict native writer; fail if a native bound is exceeded.
"$work/scidtopgn/target/release/scidtopgn" import "$work/projected.pgn" -o "$work/corpus" --on-error=abort > evidence/import.txt 2>&1
"$work/scidtopgn/target/release/scidtopgn" "$work/corpus" --count >> evidence/import.txt
# Pinned scidtopgn CLI reports "<count> games", not a bare integer.
test "$(tail -1 evidence/import.txt)" = "$n games"
rm "$work/projected.pgn"
sha256sum "$work/corpus".{si4,sn4,sg4} > "$work/before.sha256"
# File-backed only: do not allocate the entire multi-gigabyte game file.
python3 scripts/scale/paired.py --database "$work/corpus.si4" --baseline "$work/baseline-target/release/examples" --candidate "$work/candidate-target/release/examples" --games "$n" --window-only --pairs 5 --output evidence/paired-large.json
# A focused scaling diagnostic; actual elapsed preparation included, 5
# rounds, not sufficient to waive an inconclusive performance regression.
"$work/candidate-target/release/examples/parallel_prepare_bench" "$work/corpus.si4" 5 > evidence/parallel-prepare-large.json
sha256sum -c "$work/before.sha256"
sed "s|$work/||" "$work/before.sha256" > evidence/source.sha256
