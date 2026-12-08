#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP}/si5.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
revision=4a0d935680980ef135db089d7292bac18f76b1ca
git init -q "$work/scid"
git -C "$work/scid" fetch --depth=1 https://github.com/benini/scid.git "$revision"
git -C "$work/scid" checkout --detach FETCH_HEAD
test "$(git -C "$work/scid" rev-parse HEAD)" = "$revision"
echo "$revision" > evidence/oracle-revision.txt
git rev-parse HEAD > evidence/scidvault-revision.txt
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
cargo build --release --locked --example scid5_research
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
oracle="$work/build/scid"
tool="$root/target/release/examples/scid5_research"
casecheck(){
    local label="$1" pgn="$2" expected_count="$3"
    "$oracle" "$root/scripts/conformance/oracle.tcl" create "$pgn" "$work/$label.si5" SCID5 | tee "evidence/$label-created.txt"
    test "$(tail -1 "evidence/$label-created.txt")" = "$expected_count"
    sha256sum "$work/$label".{si5,sn5,sg5} > "$work/$label.source.sha256"
    "$tool" "$work/$label.si5" > "$work/$label.tsv"
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/$label.si5" "$work/$label.oracle.pgn" SCID5
    "$py" scripts/scid5/compare.py "$work/$label.tsv" "$work/$label.oracle.pgn" --output "evidence/$label-reopen-parity.json"
    "$py" scripts/scid5/compare.py "$work/$label.tsv" "$pgn" --output "evidence/$label-input-parity.json"
    sha256sum -c "$work/$label.source.sha256"
    sed "s|$work/||" "$work/$label.source.sha256" > "evidence/$label-source.sha256"
}
casecheck authored "$root/scripts/conformance/fixtures/annotated.pgn" 5
"$py" scripts/scid5/generate960.py "$work/geometry.pgn" | tee evidence/geometry-generated.txt
casecheck geometry "$work/geometry.pgn" "$(cat evidence/geometry-generated.txt)"
"$py" scripts/conformance/generate_rich.py "$work/rich.pgn" --count 1000
casecheck rich "$work/rich.pgn" 1000
