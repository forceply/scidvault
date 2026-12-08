#!/usr/bin/env bash
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP}/si5-namebench.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
base=2b3f3055ba2f49f2da44f9581dbe879438d2f28c
git fetch --depth=1 https://github.com/forceply/scidvault.git "$base"
test "$(git rev-parse FETCH_HEAD)" = "$base"
git show "$base:src/research/scid5.rs" > "$work/baseline.rs"
for arm in A A2 B; do
    mkdir "$work/$arm"
    cp scripts/scid5/namebench.rs "$work/$arm/main.rs"
    if [[ "$arm" == B ]]; then
        cp src/research/scid5.rs "$work/$arm/scid5.rs"
    else
        cp "$work/baseline.rs" "$work/$arm/scid5.rs"
    fi
    flags=()
    if [[ "$arm" == B ]]; then flags+=(--cfg candidate_bounded); fi
    rustc --edition=2024 -C opt-level=3 -C codegen-units=1 "${flags[@]}" "$work/$arm/main.rs" -o "$work/$arm/bench"
done
printf '%s\n' "$base" > evidence/baseline-revision.txt
git rev-parse HEAD > evidence/candidate-revision.txt
rustc -vV > evidence/rustc.txt
lscpu > evidence/cpu.txt
python3 scripts/scid5/namebench.py "$work" "$root/evidence/namebench.json" "$work/A/bench" "$work/A2/bench" "$work/B/bench"
