#!/usr/bin/env bash
# Invoked only after existing hosted producer and admission have finished.
set -euo pipefail
root="${1:?root}"
work="${2:?temporary runner work directory}"
db="${3:?admitted native corpus}"
blocks="${4:?complete randomized blocks}"
cd "$root"
evidence="$root/evidence"
harness=examples/public_query_qualification.rs
sha256sum "$harness" scripts/qualification/balanced_public_query.py > "$evidence/public-harness.sha256"
declare -A rev=(
    [A]=689aedfc2c05d72fe569c0195e309b586d9c8fd4
    [A2]=689aedfc2c05d72fe569c0195e309b586d9c8fd4
    [B]=3346e7afbc1e7369ef2beaa5da2308627ffa0ab8
    [R]=60d933c213d32ebaeffce1fe021cba44fdc03821
)
# The checkout location is identical across all builds; target directories are separate.
# No upstream research checkout or comparator files enter these arm trees.
args=()
for arm in A A2 B R; do
    exact="${rev[$arm]}"
    git fetch --no-tags --depth=1 origin "$exact"
    test "$(git rev-parse FETCH_HEAD)" = "$exact"
    if [[ -d "$work/pinned" ]]; then git worktree remove --force "$work/pinned"; fi
    git worktree add --detach "$work/pinned" "$exact"
    test "$(git -C "$work/pinned" rev-parse HEAD)" = "$exact"
    printf '%s %s %s\n' "$arm" "$exact" "$(git -C "$work/pinned" rev-parse HEAD^{tree})" >> "$evidence/arm-revisions.tsv"
    cp "$root/$harness" "$work/pinned/$harness"
    cmp "$root/$harness" "$work/pinned/$harness"
    test -z "$(git -C "$work/pinned" diff --name-only)"
    cp "$work/pinned/Cargo.lock" "$evidence/$arm-Cargo.lock"
    (
        cd "$work/pinned"
        cargo metadata --locked --format-version 1 > "$evidence/$arm-cargo-metadata.json"
        cargo tree --locked -e all > "$evidence/$arm-cargo-tree.txt"
        CARGO_TARGET_DIR="$work/$arm-target" cargo build --release --locked --example public_query_qualification
    )
    binary="$work/$arm-target/release/examples/public_query_qualification"
    sha256sum "$binary" >> "$evidence/arm-binaries.sha256"
    args+=(--arm "$arm=$binary")
done
python3 - "$evidence" <<'PY'
import pathlib, sys, tomllib, json
p=pathlib.Path(sys.argv[1])
base=tomllib.loads((p/"A-Cargo.lock").read_text())
assert (p/"A-Cargo.lock").read_bytes()==(p/"A2-Cargo.lock").read_bytes()
for row in base["package"]:
    if row["name"] in ("chessdb","chessdb-exec"):
        row.pop("source");row.pop("checksum")
for arm in ("A","A2","B","R"):
    data=json.loads((p/f"{arm}-cargo-metadata.json").read_text())
    for name,version in (("chessdb","0.4.0"),("chessdb-exec","0.4.0"),("chessdb-conformance","0.4.0"),("gigachess","0.5.1")):
        found=[r for r in data["packages"] if r["name"]==name]
        assert len(found)==1 and found[0]["version"]==version
        row=found[0]
        if arm in ("B","R") and name in ("chessdb","chessdb-exec"):
            assert row["source"] is None and "/research-deps/chessdb/" in row["manifest_path"]
        else:
            assert row["source"].startswith("registry+")
    if arm in ("B","R"):
        assert tomllib.loads((p/f"{arm}-Cargo.lock").read_text())==base
PY
# Complete membership evidence is emitted outside timed regions, and each timed
# process sees only one workload. Existing admission has already warmed OS caches.
python3 scripts/qualification/balanced_public_query.py --database "$db" "${args[@]}" --blocks "$blocks" --output "$evidence/public-api"
