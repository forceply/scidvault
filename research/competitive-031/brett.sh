#!/bin/bash
set -euo pipefail
root=$(pwd);here="$root/research/competitive-031";count="$1";work=$(mktemp -d);trap 'rm -rf "$work"' EXIT
mkdir -p evidence;uname -a > evidence/platform;lscpu >> evidence/platform;rustc -Vv >> evidence/platform
git init "$work/brett";git -C "$work/brett" fetch --depth 1 https://github.com/Lakis01/Brett.git e29a30cff2af9755c4288839c7b9aa5bc7a1e0e5;git -C "$work/brett" checkout --detach FETCH_HEAD
git -C "$work/brett" rev-parse HEAD > evidence/brett-revision
mkdir -p "$work/brett/examples";cp "$here/alternatives/brett.rs" "$work/brett/examples/scidvault_compare.rs"
export CARGO_TARGET_DIR="$work/target"
cargo build --release --locked --manifest-path "$here/Cargo.toml"
cp "$here/alternatives/brett-035.Cargo.lock" "$work/brett/Cargo.lock"
sha256sum "$work/brett/Cargo.lock" > evidence/brett-lock.sha256
cargo build --release --locked --manifest-path "$work/brett/Cargo.toml" --example scidvault_compare
cat > "$work/native" <<WRAP
#!/bin/sh
exec "$CARGO_TARGET_DIR/release/scidvault_external" decode "\$@"
WRAP
chmod +x "$work/native"
git init "$work/scid";git -C "$work/scid" fetch --depth 1 https://github.com/benini/scid.git ad78554b4678c62652a9f3632d3dc762ae167965;git -C "$work/scid" checkout --detach FETCH_HEAD
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release
cmake --build "$work/build" --target scid --parallel 2
curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2015-11.pgn.zst -o "$work/source.zst"
echo "ae64086175cb8b041743572c3694fd9fdd7410a54251b3b112f865ca53279141  $work/source.zst" | sha256sum -c -
zstd -dc "$work/source.zst" | python3 scripts/scid5/scale_prefix.py "$work/input.pgn" evidence/corpus.json --count "$count"
db="$work/corpus.si4";"$work/build/scid" scripts/conformance/oracle.tcl create "$work/input.pgn" "$db" SCID4 | tee evidence/import.txt
[[ $(tail -1 evidence/import.txt) == "$count" ]]
python3 scripts/comparison/run.py --database "$db" --games "$count" --pairs 5 --driver "scidvault-031=$work/native" --driver "brett-035=$CARGO_TARGET_DIR/release/examples/scidvault_compare" --output evidence/brett-structured.json
