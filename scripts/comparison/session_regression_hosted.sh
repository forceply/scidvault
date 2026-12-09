#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP:?}/session-regression.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
base=7fddfa3f5f80b352dd4bec0cade137cabcdef941
oracle=e962e4dabd40cf40119e70092c14e9a505e57f3a
{ rustc -vV; cargo -V; uname -a; lscpu; printf 'baseline=%s\noracle=%s\n' "$base" "$oracle"; git rev-parse HEAD; } > evidence/environment.txt
for item in "forceply/scidvault $base base" "intermezzo-chess/scidtopgn $oracle oracle"; do
  read -r repo rev dir <<< "$item"
  git init -q "$work/$dir"
  git -C "$work/$dir" fetch --depth=1 "https://github.com/$repo.git" "$rev"
  git -C "$work/$dir" checkout -q --detach FETCH_HEAD
  test "$(git -C "$work/$dir" rev-parse HEAD)" = "$rev"
done
python3 - "$work/base/examples/unprepared_query_bench.rs" "$root/examples/unprepared_query_bench.rs" <<'PYCOMPARE'
import pathlib, sys
a, b = [pathlib.Path(p).read_text() for p in sys.argv[1:]]
b = b.replace("""read::{
        Database as DatabaseContract, OpeningCount, OpeningRows, OpeningStatistics, SearchCount,
    },""", "read::{OpeningCount, OpeningRows, OpeningStatistics, ReadDatabase, SearchCount},")
assert a == b, "session benchmark workload changed"
PYCOMPARE
CARGO_TARGET_DIR="$work/base-target" cargo build --release --locked --manifest-path "$work/base/Cargo.toml" --example unprepared_query_bench
CARGO_TARGET_DIR="$work/head-target" cargo build --release --locked --example unprepared_query_bench
(cd "$work/oracle" && cargo build --release --locked -p scidtopgn-cli)
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst -o "$work/source.zst"
printf '%s  %s\n' aa40b3671fa3cf1072eb182892cd90b0e1e003a4a5943492f64b77e7f3fd1635 "$work/source.zst" | sha256sum -c -
zstd -dc "$work/source.zst" > "$work/source.pgn"
python3 - "$work/source.pgn" "$work/100000.pgn" <<'PYFIXTURE'
import sys
seen=0
with open(sys.argv[1],"rb") as f,open(sys.argv[2],"wb") as out:
    for line in f:
        if line.startswith(b'[Event "'):
            seen+=1
            if seen>100000: break
        if seen: out.write(line)
assert seen>100000
PYFIXTURE
"$work/oracle/target/release/scidtopgn" import "$work/100000.pgn" -o "$work/corpus" --on-error=abort > evidence/import.txt 2>&1
"$work/oracle/target/release/scidtopgn" "$work/corpus" --count >> evidence/import.txt
sha256sum "$work/100000.pgn" "$work/corpus".{si4,sn4,sg4} | sed "s|$work/||" > evidence/corpus.sha256
python3 scripts/scale/paired_sessions.py --database "$work/corpus.si4" --baseline "$work/base-target/release/examples/unprepared_query_bench" --candidate "$work/head-target/release/examples/unprepared_query_bench" --seed "${SESSION_SEED:-20261208}" --output evidence/unprepared-session-paired-100000.json
