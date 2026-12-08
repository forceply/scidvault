#!/usr/bin/env bash
set -euo pipefail
root="$(pwd)"
work="$(mktemp -d "${RUNNER_TEMP}/independent-scid.XXXXXX")"
mkdir -p evidence
revision=4a0d935680980ef135db089d7292bac18f76b1ca
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$revision"
git -C "$work/scid" checkout --detach FETCH_HEAD
test "$(git -C "$work/scid" rev-parse HEAD)" = "$revision"
printf '%s\n' "$revision" > evidence/oracle-revision.txt
git rev-parse HEAD > evidence/scidvault-revision.txt
rustc -vV > evidence/compiler.txt
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
oracle="$work/build/scid"
tool="$root/target/release/examples/native_conformance"
cargo build --release --locked --example native_conformance --example search_conformance --example shared_search_bench --example witness_conformance --example calendar_bench --example header_page_bench --example driver_conformance --example annotation_membership_bench --example fused_search_bench --example home_pawn_pruning_bench --example reachability_session_bench --example opening_prefix_bench --example parallel_count_bench --example parallel_prepare_bench
cargo build --release --locked --manifest-path qualification/logical-writer/Cargo.toml
writer="$root/qualification/logical-writer/target/release/scidvault-logical-writer-qualification"
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check 'chess==1.11.2'
py="$work/venv/bin/python"
check() {
    local label="$1" base="$2" count="$3" semantic="$4"
    sha256sum "$base".{si4,sn4,sg4} | sed "s|$work/||" > "evidence/$label-source.sha256"
    "$tool" inspect "$base.si4" > "$work/$label.native.tsv"
    "$tool" rewrite "$base.si4" "$work/$label-rewritten" | tee "evidence/$label-rewrite.txt"
    "$tool" inspect "$work/$label-rewritten/copy.si4" > "$work/$label.rewritten.tsv"
    cmp "$work/$label.native.tsv" "$work/$label.rewritten.tsv"
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$base.si4" "$work/$label.oracle.pgn" | tee "evidence/$label-count.txt"
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/$label-rewritten/copy.si4" "$work/$label.rewritten.pgn"
    cmp "$work/$label.oracle.pgn" "$work/$label.rewritten.pgn"
    "$tool" rebuild "$base.si4" "$work/$label-rebuilt" | tee "evidence/$label-rebuild.txt"
    "$tool" inspect "$work/$label-rebuilt/copy.si4" > "$work/$label.rebuilt.tsv"
    cmp "$work/$label.native.tsv" "$work/$label.rebuilt.tsv"
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/$label-rebuilt/copy.si4" "$work/$label.rebuilt.pgn"
    cmp "$work/$label.oracle.pgn" "$work/$label.rebuilt.pgn"
    sha256sum "$work/$label-rebuilt/copy".{si4,sn4,sg4} | sed "s|$work/||" > "evidence/$label-rebuilt.sha256"
    sha256sum "$work/$label.native.tsv" "$work/$label.oracle.pgn" | sed "s|$work/||" > "evidence/$label-semantic.sha256"
    test "$(grep -c '^G' "$work/$label.native.tsv")" = "$count"
    if [[ "$semantic" == yes ]]; then
        "$py" scripts/conformance/compare_pgn.py "$work/$label.native.tsv" "$work/$label.oracle.pgn" --count "$count" --output "evidence/$label-parity.json"
        "$root/target/release/examples/driver_conformance" records "$base.si4" > "$work/$label-driver.tsv"
        "$py" scripts/conformance/compare_pgn.py "$work/$label-driver.tsv" "$work/$label.oracle.pgn" --logical-names --count "$count" --output "evidence/$label-driver-parity.json"
        "$root/target/release/examples/driver_conformance" opening "$base.si4" > "$work/$label-opening.tsv"
        "$py" scripts/conformance/compare_opening.py "$work/$label-opening.tsv" "$work/$label.oracle.pgn" --output "evidence/$label-opening-parity.json"
        "$root/target/release/examples/search_conformance" "$base.si4" > "$work/$label-search.tsv"
        "$py" scripts/conformance/compare_search.py "$work/$label-search.tsv" "$work/$label.oracle.pgn" --count "$count" --output "evidence/$label-search-parity.json"
        "$root/target/release/examples/shared_search_bench" "$base.si4" > "evidence/$label-exact-modes.json"
        "$root/target/release/examples/witness_conformance" "$base.si4" > "$work/$label-witness.tsv"
        "$py" scripts/conformance/compare_witnesses.py "$work/$label-witness.tsv" "$work/$label.oracle.pgn" --count "$count" --output "evidence/$label-witness-parity.json"
        "$root/target/release/examples/calendar_bench" "$base.si4" > "evidence/$label-calendar-modes.json"
        "$root/target/release/examples/header_page_bench" "$base.si4" > "evidence/$label-header-pages.json"
        "$root/target/release/examples/annotation_membership_bench" "$base.si4" > "evidence/$label-annotation-membership.json"
        "$root/target/release/examples/fused_search_bench" "$base.si4" > "evidence/$label-fused-search.json"
        "$root/target/release/examples/home_pawn_pruning_bench" "$base.si4" > "evidence/$label-home-pawn-pruning.json"
        "$root/target/release/examples/reachability_session_bench" "$base.si4" > "evidence/$label-reachability-session.json"
        "$root/target/release/examples/opening_prefix_bench" "$base.si4" > "evidence/$label-opening-prefix.json"
        "$root/target/release/examples/parallel_count_bench" "$base.si4" 11 > "evidence/$label-parallel-count.json"
        "$root/target/release/examples/parallel_prepare_bench" "$base.si4" 11 > "evidence/$label-parallel-prepare.json"
    fi
    sha256sum -c <(sed "s|  |  $work/|" "evidence/$label-source.sha256")
}
logical_export() {
    local label="$1" input="$2" count="$3"
    local policy=()
    if [[ "$label" == heldout ]]; then policy+=(--scid-utc-date-fallback); fi
    "$py" scripts/conformance/logical_input.py "$input" "$work/$label-logical.jsonl" "${policy[@]}" 2> "evidence/$label-logical-input-policy.json"
    "$writer" "$work/$label-logical.jsonl" "$work/$label-created" | tee "evidence/$label-logical-create.txt"
    "$tool" inspect "$work/$label-created/database.si4" > "$work/$label-created.tsv"
    "$py" scripts/conformance/compare_pgn.py "$work/$label-created.tsv" "$input" --count "$count" --output "evidence/$label-logical-tree-parity.json"
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/$label-created/database.si4" "$work/$label-created.pgn"
    "$py" scripts/conformance/compare_pgn.py "$work/$label-created.tsv" "$work/$label-created.pgn" --count "$count" --output "evidence/$label-logical-independent-reopen.json"
    "$py" scripts/conformance/compare_logical_export.py "$work/$label.si4" "$work/$label-created/database.si4" "$work/$label.oracle.pgn" "$work/$label-created.pgn" --count "$count" --output "evidence/$label-logical-header-summary.json"
    sha256sum "$work/$label-created/database".{si4,sn4,sg4} | sed "s|$work/||" > "evidence/$label-created.sha256"
}
# Independently authored fixture, never used in Brett comparisons.
"$oracle" "$root/scripts/conformance/oracle.tcl" create "$root/scripts/conformance/fixtures/annotated.pgn" "$work/authored.si4"
check authored "$work/authored" 5 yes
logical_export authored "$root/scripts/conformance/fixtures/annotated.pgn" 5
# Independently generated annotation trees with stable source seed and
# original PGN-to-native comparison; not a self-roundtrip.
"$py" scripts/conformance/generate_rich.py "$work/generated.pgn" --count 1000
sha256sum "$work/generated.pgn" | sed "s|$work/||" > evidence/generated-pgn.sha256
"$oracle" "$root/scripts/conformance/oracle.tcl" create "$work/generated.pgn" "$work/generated.si4"
check generated "$work/generated" 1000 yes
logical_export generated "$work/generated.pgn" 1000
"$py" scripts/conformance/compare_pgn.py "$work/generated.native.tsv" "$work/generated.pgn" --count 1000 --output evidence/generated-input-parity.json

# Original upstream SCID native corpus. Retrieved in place, not redistributed.
check official "$work/scid/gtest/res_database" 1339 no
# Held-out real games from a distinct slice never given to Brett.
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst -o "$work/lichess.zst"
printf '%s  %s\n' aa40b3671fa3cf1072eb182892cd90b0e1e003a4a5943492f64b77e7f3fd1635 "$work/lichess.zst" | sha256sum -c -
zstd -dc "$work/lichess.zst" > "$work/lichess.pgn"
python3 - "$work/lichess.pgn" "$work/heldout.pgn" <<'PY'
import sys
n=0
with open(sys.argv[1],"rb") as src,open(sys.argv[2],"wb") as out:
    for line in src:
        if line.startswith(b'[Event "'):
            n+=1
            if n>27000: break
        if 25000<n<=27000: out.write(line)
assert n>27000
PY
sha256sum "$work/heldout.pgn" | sed "s|$work/||" > evidence/heldout-pgn.sha256
"$oracle" "$root/scripts/conformance/oracle.tcl" create "$work/heldout.pgn" "$work/heldout.si4"
check heldout "$work/heldout" 2000 yes
logical_export heldout "$work/heldout.pgn" 2000
