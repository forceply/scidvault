#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP}/scid-scale.XXXXXX")"
trap 'git worktree remove --force "$work/baseline" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir -p evidence
base=fbe9adf128bc4a8df40c65a3f04ccc67ee93f747
oracle=4a0d935680980ef135db089d7292bac18f76b1ca
git fetch --depth=1 origin "$base"
git worktree add --detach "$work/baseline" "$base"
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$oracle"
git -C "$work/scid" checkout --detach FETCH_HEAD
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; printf 'baseline=%s\noracle=%s\n' "$base" "$oracle"; git rev-parse HEAD; } > evidence/environment.txt
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
CARGO_TARGET_DIR="$work/baseline-target" cargo build --release --locked --manifest-path "$work/baseline/Cargo.toml" --example physical_bench --example file_backed_bench
CARGO_TARGET_DIR="$work/candidate-target" cargo build --release --locked --example physical_bench --example file_backed_bench --example ranked_page_bench --example header_page_bench --example shared_search_bench --example reachability_session_bench --example opening_prefix_bench
# Exact same source archive used by CBVault's pinned corpus manifest.
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2015-11.pgn.zst -o "$work/source.zst"
printf '%s  %s\n' ae64086175cb8b041743572c3694fd9fdd7410a54251b3b112f865ca53279141 "$work/source.zst" | sha256sum -c -
# SCID4 has a 524,287 distinct-site limit. Online game URLs can
# exceed it; normalize that one field explicitly for this benchmark
# and retain source-prefix hash plus a projection/count receipt.
zstd -dc "$work/source.zst" | python3 scripts/scale/project_corpus.py "$work/million.pgn" evidence/corpus-projection.json
sha256sum "$work/million.pgn" | sed "s|$work/||" > evidence/input.sha256
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" create "$work/million.pgn" "$work/million.si4" | tee evidence/import.txt
test "$(tail -1 evidence/import.txt)" = 1000000
sha256sum "$work/million".{si4,sn4,sg4} > "$work/before.sha256"
python3 scripts/scale/paired.py --database "$work/million.si4" --baseline "$work/baseline-target/release/examples" --candidate "$work/candidate-target/release/examples" --games 1000000 --output evidence/paired-million.json
"$work/candidate-target/release/examples/ranked_page_bench" "$work/million.si4" > evidence/ranked-million.json
"$work/candidate-target/release/examples/header_page_bench" "$work/million.si4" > evidence/header-million.json
"$work/candidate-target/release/examples/shared_search_bench" "$work/million.si4" > evidence/exact-million.json
"$work/candidate-target/release/examples/reachability_session_bench" "$work/million.si4" > evidence/reachability-session-million.json
"$work/candidate-target/release/examples/opening_prefix_bench" "$work/million.si4" > evidence/opening-prefix-million.json
sha256sum -c "$work/before.sha256"
sed "s|$work/||" "$work/before.sha256" > evidence/source.sha256
