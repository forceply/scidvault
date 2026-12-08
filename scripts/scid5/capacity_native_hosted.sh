#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
tier="$1"
work="$(mktemp -d "${RUNNER_TEMP:?}/si5-native-capacity.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
oracle=4a0d935680980ef135db089d7292bac18f76b1ca
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$oracle"
git -C "$work/scid" checkout --detach FETCH_HEAD
test "$(git -C "$work/scid" rev-parse HEAD)" = "$oracle"
{ rustc -vV; cargo -V; c++ --version; uname -a; lscpu; free -m; df -h "$work"; echo "$oracle"; git rev-parse HEAD; } > evidence/environment.txt
cp scripts/scid5/capacity_official.cpp "$work/scid/scidvault_capacity.cpp"
cat >> "$work/scid/CMakeLists.txt" <<'CMAKE'
add_executable(scid_capacity_compare ${SCID_SRC} scidvault_capacity.cpp)
target_compile_definitions(scid_capacity_compare PRIVATE main=scid_application_main)
target_include_directories(scid_capacity_compare PRIVATE ${TCL_INCLUDE_PATH} "${CMAKE_CURRENT_SOURCE_DIR}/src")
target_link_libraries(scid_capacity_compare PRIVATE polyglot ${CMAKE_THREAD_LIBS_INIT} ${TCL_LIBRARY})
CMAKE
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid scid_capacity_compare --parallel 2
cargo build --release --locked --example scid5_research --example scid5_read_bench --example scid5_capacity_compare
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
db="$work/corpus.si5"
export SCID5_LARGE_CORPUS=1
producer="$work/build/scid"
reader="$root/target/release/examples/scid5_research"
native="$root/target/release/examples/scid5_capacity_compare"
reference="$work/build/scid_capacity_compare"
script="$root/scripts/conformance/oracle.tcl"
sha256sum "$native" "$reference" "$reader" > evidence/binaries.sha256
sample() {
    local first="$1" n="$2" label="$3"
    echo "PGN oracle sample $label: first=$first count=$n"
    "$producer" "$script" export-range "$db" "$work/sample.pgn" SCID5 "$first" "$n" | tee "evidence/$label-count.txt"
    test "$(tail -1 "evidence/$label-count.txt")" = "$n"
    "$reader" "$db" --range "$first" "$n" | "$py" scripts/scid5/compare.py /dev/stdin "$work/sample.pgn" --extended --output "evidence/$label-physical.json"
    "$reader" --owned "$db" --range "$first" "$n" | "$py" scripts/scid5/compare.py /dev/stdin "$work/sample.pgn" --extended --owned --output "evidence/$label-owned.json"
    "$py" - "$n" "evidence/$label-physical.json" "evidence/$label-owned.json" <<'PY'
import sys,json
n=int(sys.argv[1])
a,b=[json.load(open(p))["counts"] for p in sys.argv[2:]]
assert a==b and a["records"]==n,(a,b,n)
PY
    rm "$work/sample.pgn"
}
check_native() {
    local count="$1" label="$2"
    sha256sum "$work/corpus".{si5,sn5,sg5} > "$work/before.sha256"
    sed "s|$work/||" "$work/before.sha256" > "evidence/$label-source.sha256"
    wc -c "$work/corpus".{si5,sn5,sg5} > "evidence/$label-native-sizes.txt"
    df -h "$work" | tee -a evidence/environment.txt
    echo "native capacity byte comparison: $label ($count games)"
    "$py" scripts/scid5/capacity_compare.py "$native" "$reference" "$db" "evidence/$label-native-parity.json" --count "$count"
    sha256sum -c "$work/before.sha256"
}
if [[ "$tier" == smoke ]]; then
    for label in rich heldout; do
        if [[ "$label" == rich ]]; then
            "$py" scripts/conformance/generate_rich.py "$work/input.pgn" --count 1000
            n=1000
        else
            "$py" scripts/scid5/generate_heldout.py "$work/input.pgn"
            n=7
        fi
        "$producer" "$script" create "$work/input.pgn" "$db" SCID5 | tee "evidence/$label-import.txt"
        test "$(tail -1 "evidence/$label-import.txt")" = "$n"
        check_native "$n" "$label"
        sample 0 "$n" "$label-full"
        sha256sum -c "$work/before.sha256"
        rm "$work/corpus".{si5,sn5,sg5} "$work/input.pgn"
    done
    exit 0
fi
case "$tier" in 5000000|10000000) ;; *) exit 2;; esac
"$py" - "$tier" <<'PY' > evidence/archives.tsv
import json,sys
j=json.load(open("scripts/scale/large-corpus-sources.json"))
for s in j["source_order"][:j["tiers"][sys.argv[1]]]:
    print(s["month"],s["sha256"],sep="\t")
PY
(
    while IFS=$'\t' read -r month sha; do
        echo "download archive $month" >&2
        curl --fail --location --retry 3 "https://database.lichess.org/standard/lichess_db_standard_rated_$month.pgn.zst" -o "$work/source.zst"
        printf '%s  %s\n' "$sha" "$work/source.zst" | sha256sum -c - >&2
        echo "consume verified archive $month" >&2
        zstd -dc "$work/source.zst"
        rm "$work/source.zst"
        echo "archive $month consumed" >&2
    done < evidence/archives.tsv
) | "$py" scripts/scid5/capacity_import.py "$producer" "$script" "$db" "$work" evidence/input-projection.json --count "$tier"
echo "capacity import and archive verification complete"
check_native "$tier" corpus
for ((first=0; first<tier; first+=1000000)); do
    sample "$first" 256 "sample-$first"
done
sample "$((tier-256))" 256 sample-final
sha256sum -c "$work/before.sha256"
"$py" scripts/scid5/capacity_timing.py "$root/target/release/examples/scid5_read_bench" "$db" evidence/corpus-native-parity.json evidence/timings.json
sha256sum -c "$work/before.sha256"
