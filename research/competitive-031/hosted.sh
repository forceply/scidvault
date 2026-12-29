#!/usr/bin/env bash
set -euo pipefail
root=$(pwd); here="$root/research/competitive-031"; family="$1"; count="$2"; mode="${3:-full}"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir -p evidence
git rev-parse HEAD > evidence/source-revision
uname -a > evidence/platform; lscpu >> evidence/platform; rustc -Vv >> evidence/platform
git init "$work/scid"; git -C "$work/scid" fetch --depth 1 https://github.com/benini/scid.git ad78554b4678c62652a9f3632d3dc762ae167965
git -C "$work/scid" checkout --detach FETCH_HEAD
git -C "$work/scid" rev-parse HEAD > evidence/official-revision
cp "$here/official_query.cpp" "$work/scid/scidvault_external.cpp"
cat >> "$work/scid/CMakeLists.txt" <<'CMAKE'
add_executable(scid_external_query ${SCID_SRC} scidvault_external.cpp)
target_compile_definitions(scid_external_query PRIVATE main=scid_application_main)
target_include_directories(scid_external_query PRIVATE ${TCL_INCLUDE_PATH} "${CMAKE_CURRENT_SOURCE_DIR}/src")
target_link_libraries(scid_external_query PRIVATE polyglot ${CMAKE_THREAD_LIBS_INIT} ${TCL_LIBRARY})
set_property(TARGET scid_external_query PROPERTY INTERPROCEDURAL_OPTIMIZATION_RELEASE True)
CMAKE
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release
cmake --build "$work/build" --target scid scid_external_query --parallel 2
export CARGO_TARGET_DIR="$work/target"
cargo build --release --locked --manifest-path "$here/Cargo.toml"
extra=(--certified)
if [[ "$mode" == query-only ]]; then extra+=(--query-only); elif [[ "$count" -lt 1000000 ]]; then
 cargo build --release --locked --manifest-path "$here/alternatives/chess-rw/Cargo.toml"
 extra+=(--chess-rw "$CARGO_TARGET_DIR/release/external-chess-rw-compare");
fi
if [[ "$family" == SCID4 && "$mode" != query-only ]]; then
 cargo install --locked --version 0.2.0 scidtopgn-cli --root "$work/scidtopgn"
 extra+=(--scidtopgn "$work/scidtopgn/bin/scidtopgn")
fi
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2015-11.pgn.zst -o "$work/source.zst"
echo "ae64086175cb8b041743572c3694fd9fdd7410a54251b3b112f865ca53279141  $work/source.zst" | sha256sum -c -
zstd -dc "$work/source.zst" | python3 scripts/scid5/scale_prefix.py "$work/input.pgn" evidence/corpus.json --count "$count"
rm "$work/source.zst"
ext=si4; [[ "$family" == SCID4 ]] || ext=si5
db="$work/corpus.$ext"
"$work/build/scid" scripts/conformance/oracle.tcl create "$work/input.pgn" "$db" "$family" | tee evidence/import.txt
[[ $(tail -1 evidence/import.txt) == "$count" ]]
event=$(python3 -c 'import sys,re; f=open(sys.argv[1]); print(re.search(r"\[Event \"(.*)\"\]",next(f)).group(1))' "$work/input.pgn")
printf '%s\n' "$event" > evidence/event.txt
(cd "$work"; sha256sum corpus.* > "$root/evidence/database.sha256"; du -b corpus.* > "$root/evidence/database-bytes.tsv")
pairs=3; reps=7
if [[ "$count" -ge 1000000 ]]; then pairs=2; reps=3; fi
python3 "$here/run.py" --native "$CARGO_TARGET_DIR/release/scidvault_external" --official-query "$work/build/scid_external_query" --official "$work/build/scid" --family "$family" --db "$db" --event "$event" --count "$count" --pairs "$pairs" --reps "$reps" --work "$work/measure" --out evidence/results.json "${extra[@]}"
(cd "$work"; sha256sum -c "$root/evidence/database.sha256")

