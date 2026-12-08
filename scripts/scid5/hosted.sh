#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
case_name="${1:?specify authored, geometry, starts960, rich or metadata}"
work="$(mktemp -d "${RUNNER_TEMP}/si5.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
revision="${SCID_ORACLE_REVISION:-4a0d935680980ef135db089d7292bac18f76b1ca}"
case "$revision" in
    4a0d935680980ef135db089d7292bac18f76b1ca|ab013bd078d7a4d1afb1460f5111f366dc5679a4|22aba17c8e41791637a7ca81c17e790394cba744|ad78554b4678c62652a9f3632d3dc762ae167965) ;;
    *) echo "unqualified oracle revision" >&2; exit 2 ;;
esac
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
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/$label.si5" "$work/$label.oracle.pgn" SCID5
    # Keep the original independently authored geometry and native producer
    # output even on a failure. No private or third-party fixture content.
    if [[ "$label" == geometry || "$label" == starts960 || "$label" == heldout || "$label" == edge960 ]]; then
        cp "$pgn" "evidence/$label-input.pgn"
        cp "$work/$label.oracle.pgn" "evidence/$label-oracle.pgn"
        cp "$work/$label".{si5,sn5,sg5} evidence/
        "$py" scripts/scid5/diagnose_geometry.py "$work/$label.si5" > "evidence/$label-raw.json"
    fi
    local status=0
    "$tool" "$work/$label.si5" > "evidence/$label.tsv" 2> "evidence/$label-reader.log" || status=$?
    cat "evidence/$label-reader.log"
    sha256sum -c "$work/$label.source.sha256"
    sed "s|$work/||" "$work/$label.source.sha256" > "evidence/$label-source.sha256"
    if (( status != 0 )); then return "$status"; fi
    local extra=()
    if [[ "$label" == heldout || "$label" == authored || "$label" == edge960 ]]; then extra+=(--extended); fi
    "$py" scripts/scid5/compare.py "evidence/$label.tsv" "$work/$label.oracle.pgn" "${extra[@]}" --output "evidence/$label-reopen-parity.json"
    local producer_loss=0
    if [[ "$revision" == ab013bd078d7a4d1afb1460f5111f366dc5679a4 && "$label" == authored ]]; then
        producer_loss=1
        # Keep the actual failed original-input gate and exact producer
        # members. A separately classified receipt is NOT lossless parity.
        cp "$pgn" "evidence/$label-input.pgn"
        cp "$work/$label.oracle.pgn" "evidence/$label-oracle.pgn"
        cp "$work/$label".{si5,sn5,sg5} evidence/
        "$py" scripts/scid5/diagnose_geometry.py "$work/$label.si5" > "evidence/$label-raw.json"
        if "$py" scripts/scid5/compare.py "evidence/$label.tsv" "$pgn" "${extra[@]}" --output "evidence/$label-input-parity.json" > "evidence/$label-original-input-failure.log" 2>&1; then
            echo "Historical defect not reproduced: re-evaluate exact classification" >&2
            return 1
        fi
        "$py" scripts/scid5/compare.py "evidence/$label.tsv" "$pgn" "${extra[@]}" --known-502-authored-loss --output "evidence/$label-classified-producer-loss.json"
    else
        "$py" scripts/scid5/compare.py "evidence/$label.tsv" "$pgn" "${extra[@]}" --output "evidence/$label-input-parity.json"
    fi
    # Owned portable projection must independently match the same export.
    # The raw physical reader remains separately qualified.
    "$tool" --owned "$work/$label.si5" > "evidence/$label-owned.tsv"
    "$py" scripts/scid5/compare.py "evidence/$label-owned.tsv" "$work/$label.oracle.pgn" "${extra[@]}" --owned --output "evidence/$label-owned-reopen-parity.json"
    if (( producer_loss )); then
        "$py" scripts/scid5/compare.py "evidence/$label-owned.tsv" "$pgn" "${extra[@]}" --known-502-authored-loss --owned --output "evidence/$label-owned-classified-producer-loss.json"
    else
        "$py" scripts/scid5/compare.py "evidence/$label-owned.tsv" "$pgn" "${extra[@]}" --owned --output "evidence/$label-owned-input-parity.json"
    fi

    sha256sum -c "$work/$label.source.sha256"
    sed "s|$work/||" "$work/$label.source.sha256" > "evidence/$label-source.sha256"
}
case "$case_name" in
    authored) casecheck authored "$root/scripts/conformance/fixtures/annotated.pgn" 5 ;;
    geometry)
        fixture="$root/scripts/scid5/fixtures/geometry-48130628491"
        (cd "$fixture" && sha256sum -c geometry-source.sha256)
        "$tool" "$fixture/geometry.si5" > evidence/preserved-geometry.tsv
        "$py" scripts/scid5/compare.py evidence/preserved-geometry.tsv "$fixture/geometry-input.pgn" --output evidence/preserved-input-parity.json
        "$py" scripts/scid5/compare.py evidence/preserved-geometry.tsv "$fixture/geometry-oracle.pgn" --output evidence/preserved-oracle-parity.json
        (cd "$fixture" && sha256sum -c geometry-source.sha256)
        "$py" scripts/scid5/generate960.py "$work/geometry.pgn" | tee evidence/geometry-generated.txt
        casecheck geometry "$work/geometry.pgn" "$(cat evidence/geometry-generated.txt)" ;;
    edge960)
        "$py" scripts/scid5/generate_edge960.py "$work/edge960.pgn"
        casecheck edge960 "$work/edge960.pgn" 5 ;;
    starts960)
        "$py" scripts/scid5/generate_starts.py "$work/starts960.pgn"
        casecheck starts960 "$work/starts960.pgn" 960 ;;
    metadata)
        fixture="$root/scripts/conformance/fixtures/annotated.pgn"
        path="$work/metadata.si5"
        "$oracle" "$root/scripts/conformance/oracle.tcl" create "$fixture" "$path" SCID5
        "$oracle" "$root/scripts/scid5/metadata_oracle.tcl" set "$path"
        "$py" scripts/scid5/metadata_case.py mutate "$path"
        sha256sum "$work/metadata".{si5,sn5,sg5} > "$work/metadata-source.sha256"
        cp "$work/metadata".{si5,sn5,sg5} evidence/
        "$oracle" "$root/scripts/scid5/metadata_oracle.tcl" read "$path" > evidence/metadata-oracle.tsv
        "$oracle" "$root/scripts/conformance/oracle.tcl" export "$path" "$work/metadata-oracle.pgn" SCID5
        "$tool" "$path" > evidence/metadata.tsv
        "$tool" --raw-names "$path" > evidence/metadata-names.tsv
        "$py" scripts/scid5/metadata_case.py verify "$path" evidence/metadata.tsv evidence/metadata-names.tsv evidence/metadata-oracle.tsv evidence/metadata-parity.json
        "$py" scripts/scid5/compare.py evidence/metadata.tsv "$work/metadata-oracle.pgn" --output evidence/metadata-reopen-parity.json
        "$py" scripts/scid5/compare.py evidence/metadata.tsv "$fixture" --output evidence/metadata-input-parity.json
        "$tool" --owned "$path" > evidence/metadata-owned.tsv
        "$py" scripts/scid5/compare.py evidence/metadata-owned.tsv "$work/metadata-oracle.pgn" --owned --output evidence/metadata-owned-reopen-parity.json
        "$py" scripts/scid5/compare.py evidence/metadata-owned.tsv "$fixture" --owned --output evidence/metadata-owned-input-parity.json
        sha256sum -c "$work/metadata-source.sha256"
        ;;
    batch)
        "$py" scripts/scid5/generate_heldout.py "$work/full.pgn"
        "$py" scripts/scid5/scale_prefix.py "$work/expected.pgn" evidence/batch-prefix.json --count 6 < "$work/full.pgn"
        "$py" scripts/scid5/capacity_import.py "$oracle" "$root/scripts/conformance/oracle.tcl" "$work/batch.si5" "$work" evidence/batch-import.json --count 6 --batch 2 < "$work/full.pgn"
        sha256sum "$work/batch".{si5,sn5,sg5} > "$work/batch.sha256"
        mkfifo "$work/batch-oracle.pgn"
        "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/batch.si5" "$work/batch-oracle.pgn" SCID5 > evidence/batch-oracle-count.txt &
        pid=$!
        trap 'kill "$pid" 2>/dev/null || true; rm -rf "$work"' EXIT
        "$tool" "$work/batch.si5" | "$py" scripts/scid5/compare.py /dev/stdin "$work/batch-oracle.pgn" --extended --output evidence/batch-reopen-parity.json
        wait "$pid"
        trap 'rm -rf "$work"' EXIT
        test "$(tail -1 evidence/batch-oracle-count.txt)" = 6
        "$tool" --owned "$work/batch.si5" | "$py" scripts/scid5/compare.py /dev/stdin "$work/expected.pgn" --extended --owned --output evidence/batch-owned-input-parity.json
        sha256sum -c "$work/batch.sha256"
        ;;
    heldout)
        "$py" scripts/scid5/generate_heldout.py "$work/heldout.pgn"
        casecheck heldout "$work/heldout.pgn" 7 ;;
    rich)
        "$py" scripts/conformance/generate_rich.py "$work/rich.pgn" --count 1000
        casecheck rich "$work/rich.pgn" 1000 ;;
    *) exit 2 ;;
esac
