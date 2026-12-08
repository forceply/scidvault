#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP}/historical-scid.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
old=44da7c61cdf1bb32c6557d1f35009d70fa5257af
current=4a0d935680980ef135db089d7292bac18f76b1ca
fetch() {
    local path="$1" revision="$2"
    git init -q "$path"
    git -C "$path" fetch --depth=1 https://github.com/benini/scid.git "$revision"
    git -C "$path" checkout --detach FETCH_HEAD
    test "$(git -C "$path" rev-parse HEAD)" = "$revision"
}
fetch "$work/old" "$old"
fetch "$work/current" "$current"
printf 'producer=%s\nreader=%s\n' "$old" "$current" > evidence/oracles.txt
git rev-parse HEAD > evidence/scidvault-revision.txt
# Configure-free build of the historical command-line writer. Compatibility
# flags concern only this hosted GPL oracle, never production Rust.
sed '/^!/d' "$work/old/Makefile.conf" > "$work/old/Makefile"
make -C "$work/old" -j2 pgnscid 'COMPILE=g++ -std=gnu++98 -fpermissive -include cstdlib -include cstring' \
    LINK=g++ 'OBJS=$(SCIDOBJS)' OPTIMIZE=-O2 WARNINGS= PROFILE= DEBUG= SCIDFLAGS=-DTCL_ONLY "TCL_INCLUDE=$(pkg-config --cflags tcl)" "ZLIB=-lz $(pkg-config --libs tcl)"
cmake -S "$work/current" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DCMAKE_INTERPROCEDURAL_OPTIMIZATION_RELEASE=OFF
cmake --build "$work/build" --target scid --parallel 2
cargo build --release --locked --example native_conformance --example driver_conformance
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
oracle="$work/build/scid"
tool="$root/target/release/examples/native_conformance"
driver="$root/target/release/examples/driver_conformance"
casecheck(){
    local label="$1" input="$2" count="$3"
    "$work/old/pgnscid" "$input" "$work/$label"
    "$py" - "$work/$label.si3" "$count" <<'PY'
import sys
from pathlib import Path
b=Path(sys.argv[1]).read_bytes()
n=int(sys.argv[2])
assert b[:8]==b"Scid.si\0" and int.from_bytes(b[8:10],"big")==300
assert int.from_bytes(b[14:17],"big")==n and len(b)==128+46*n
PY
    sha256sum "$work/$label".{si3,sn3,sg3} > "$work/$label.sha256"
    for suffix in si sn sg; do cp "$work/$label.${suffix}3" "$work/$label.${suffix}4"; done
    sha256sum "$work/$label".{si4,sn4,sg4} > "$work/$label.alias.sha256"
    "$oracle" "$root/scripts/conformance/oracle.tcl" export "$work/$label.si4" "$work/$label.oracle.pgn"
    "$tool" inspect "$work/$label.si3" > "$work/$label.native.tsv"
    "$driver" records "$work/$label.si3" > "$work/$label.driver.tsv"
    "$py" scripts/conformance/compare_pgn.py "$work/$label.native.tsv" "$work/$label.oracle.pgn" --count "$count" --output "evidence/$label-physical.json"
    "$py" scripts/conformance/compare_pgn.py "$work/$label.driver.tsv" "$work/$label.oracle.pgn" --logical-names --count "$count" --output "evidence/$label-logical.json"
    "$driver" opening "$work/$label.si3" > "$work/$label-opening.tsv"
    "$py" scripts/conformance/compare_opening.py "$work/$label-opening.tsv" "$work/$label.oracle.pgn" --output "evidence/$label-opening.json"
    sha256sum -c "$work/$label.sha256"
    sha256sum -c "$work/$label.alias.sha256"
    sed "s|$work/||" "$work/$label.sha256" > "evidence/$label-source.sha256"
    if [[ -n "${SCID3_INTERCHANGE_DIR:-}" ]]; then
        mkdir -p "$SCID3_INTERCHANGE_DIR"
        cp "$work/$label".{si3,sn3,sg3} "$SCID3_INTERCHANGE_DIR/"
    fi
}
# Old parsers have their own PGN limitations. Compare to an independent
# reader of the actual produced triple, then separately check input fidelity.
casecheck authored "$root/scripts/conformance/fixtures/annotated.pgn" 5
"$py" scripts/conformance/generate_rich.py "$work/generated.pgn" --count 1000
casecheck generated "$work/generated.pgn" 1000
