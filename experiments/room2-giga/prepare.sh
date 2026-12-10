#!/usr/bin/env bash
# Experimental B only. No production dependency update. Exact registry
# source is verified before the independently authored patch is applied.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
dir="$root/experiments/room2-giga/local"
test ! -e "$dir"
mkdir -p "$dir"
archive="$dir/gigachess-0.4.1.crate"
curl --fail --silent --show-error --location --retry 3 https://static.crates.io/crates/gigachess/gigachess-0.4.1.crate -o "$archive"
printf '%s  %s\n' c23f788e7b4e46b74d3bf1f23523b36b2322b2c737de8dcc42822e2ba9fbf2fa "$archive" | sha256sum -c -
tar -xzf "$archive" -C "$dir"
patch --batch --forward -d "$dir/gigachess-0.4.1" -p1 < experiments/room2-giga/checked-hint.patch
mkdir -p evidence
sha256sum experiments/room2-giga/checked-hint.patch "$dir/gigachess-0.4.1/src/board.rs" > evidence/experimental-gigachess.sha256
cat >> Cargo.toml <<'TOML'

[patch.crates-io]
gigachess = { path = "experiments/room2-giga/local/gigachess-0.4.1" }
TOML
python3 - <<'PYLOCK'
from pathlib import Path
p=Path("Cargo.lock")
s=p.read_text()
old='''name = "gigachess"
version = "0.4.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c23f788e7b4e46b74d3bf1f23523b36b2322b2c737de8dcc42822e2ba9fbf2fa"'''
assert s.count(old)==1
p.write_text(s.replace(old,'name = "gigachess"\nversion = "0.4.1"'))
PYLOCK
sha256sum Cargo.toml Cargo.lock >> evidence/experimental-gigachess.sha256

# Only candidate B and patched correctness jobs change the consumer.
patch --batch --forward -p1 < experiments/room2-giga/scidvault-color.patch
sha256sum experiments/room2-giga/scidvault-color.patch src/codec.rs >> evidence/experimental-gigachess.sha256
