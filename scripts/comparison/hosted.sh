#!/usr/bin/env bash
set -euo pipefail
root="$(pwd)"
work="$(mktemp -d "${RUNNER_TEMP}/scid-comparison.XXXXXX")"
export CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
mkdir -p evidence
{ rustc -vV; cargo -V; uname -a; lscpu; free -m; df -h "$work"; printf "profile=lto-off/codegen-units-16/jobs-2\n"; } > evidence/environment.txt
git rev-parse HEAD > evidence/scidvault-revision.txt
fetch() {
  local repo="$1" rev="$2" dir="$3"
  git init -q "$dir"
  git -C "$dir" fetch --depth=1 "https://github.com/$repo.git" "$rev"
  git -C "$dir" checkout -q --detach FETCH_HEAD
  test "$(git -C "$dir" rev-parse HEAD)" = "$rev"
  printf '%s %s\n' "$repo" "$rev" >> "$root/evidence/reference-revisions.txt"
}
if [[ "${COMPARE_BRETT:-1}" == 1 ]]; then
  fetch Lakis01/Brett 61cf21fa7f9a05f7031df5287e20b04741d9a7be "$work/brett"
fi
fetch intermezzo-chess/scidtopgn e962e4dabd40cf40119e70092c14e9a505e57f3a "$work/scidtopgn"
fetch Fab2bprog/chess-scid-rw 6253187d211ed872a3b545fc251e85fec88dd8f8 "$work/chess-scid-rw"
mkdir -p "$work/scidtopgn/crates/scidtopgn/examples"
if [[ "${COMPARE_BRETT:-1}" == 1 ]]; then
  cp scripts/comparison/brett.rs "$work/brett/examples/scidvault_compare.rs"
  cp scripts/comparison/brett_postings.rs "$work/brett/examples/scidvault_postings.rs"
fi
cp scripts/comparison/scidtopgn.rs "$work/scidtopgn/crates/scidtopgn/examples/scidvault_compare.rs"
cp scripts/comparison/chess-scid-rw.rs "$work/chess-scid-rw/examples/scidvault_compare.rs"
cargo build --release --locked --example physical_bench --example postings_bench --example calendar_bench --example header_page_bench --example ranked_page_bench --example annotation_membership_bench --example session_page_bench --example fused_search_bench --example home_pawn_pruning_bench --example reachability_session_bench --example opening_prefix_bench --example opening_filter_bench --example unprepared_query_bench --example parallel_count_bench --example parallel_prepare_bench
if [[ "${COMPARE_BRETT:-1}" == 1 ]]; then
  (cd "$work/brett" && cargo build --release --locked --example scidvault_compare --example scidvault_postings)
fi
(cd "$work/scidtopgn" && cargo build --release --locked -p scidtopgn --example scidvault_compare)
(cd "$work/scidtopgn" && cargo build --release --locked -p scidtopgn-cli)
(cd "$work/chess-scid-rw" && cargo build --release --locked --no-default-features --example scidvault_compare)
# Official Lichess source data, pinned by CBVault's original corpus manifest.
url=https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst
hash=aa40b3671fa3cf1072eb182892cd90b0e1e003a4a5943492f64b77e7f3fd1635
curl --fail --location --retry 3 "$url" -o "$work/source.pgn.zst"
printf '%s  %s\n' "$hash" "$work/source.pgn.zst" | sha256sum -c -
zstd -dc "$work/source.pgn.zst" > "$work/source.pgn"
# Lichess standard dump has one Event tag starting each record, no Event
# tags inside movetext. Independently check generated native record count.
tiers=(1000 25000)
if [[ "${COMPARE_BRETT:-1}" == 1 ]]; then tiers+=(100000); fi
for n in "${tiers[@]}"; do
  python3 - "$work/source.pgn" "$work/$n.pgn" "$n" <<'PY'
import sys
source,target,count=sys.argv[1],sys.argv[2],int(sys.argv[3])
seen=0
with open(source,"rb") as f,open(target,"wb") as out:
    for line in f:
        if line.startswith(b'[Event "'):
            seen+=1
            if seen>count: break
        if seen: out.write(line)
assert seen>count
PY
  "$work/scidtopgn/target/release/scidtopgn" import "$work/$n.pgn" -o "$work/corpus-$n" --on-error=abort > "evidence/scid-import-$n.txt" 2>&1
  "$work/scidtopgn/target/release/scidtopgn" "$work/corpus-$n" --count >> "evidence/scid-import-$n.txt"
  if [[ "${COMPARE_BRETT:-1}" == 1 ]]; then
    python3 scripts/comparison/postings_compare.py --database "$work/corpus-$n.si4" \
      --native "$root/target/release/examples/postings_bench" \
      --brett "$work/brett/target/release/examples/scidvault_postings" \
      --output "evidence/postings-$n.json"
  fi
  "$root/target/release/examples/calendar_bench" "$work/corpus-$n.si4" > "evidence/calendar-$n.json"
  "$root/target/release/examples/header_page_bench" "$work/corpus-$n.si4" > "evidence/header-pages-$n.json"
  "$root/target/release/examples/ranked_page_bench" "$work/corpus-$n.si4" > "evidence/ranked-pages-$n.json"
  "$root/target/release/examples/annotation_membership_bench" "$work/corpus-$n.si4" > "evidence/annotation-membership-$n.json"
  "$root/target/release/examples/session_page_bench" "$work/corpus-$n.si4" > "evidence/session-pages-$n.json"
  "$root/target/release/examples/fused_search_bench" "$work/corpus-$n.si4" > "evidence/fused-search-$n.json"
  "$root/target/release/examples/home_pawn_pruning_bench" "$work/corpus-$n.si4" > "evidence/home-pawn-pruning-$n.json"
  "$root/target/release/examples/reachability_session_bench" "$work/corpus-$n.si4" > "evidence/reachability-session-$n.json"
  "$root/target/release/examples/opening_prefix_bench" "$work/corpus-$n.si4" > "evidence/opening-prefix-$n.json"
  "$root/target/release/examples/opening_filter_bench" "$work/corpus-$n.si4" > "evidence/opening-filter-$n.json"
  "$root/target/release/examples/parallel_count_bench" "$work/corpus-$n.si4" 21 > "evidence/parallel-count-$n.json"
  "$root/target/release/examples/parallel_prepare_bench" "$work/corpus-$n.si4" 21 > "evidence/parallel-prepare-$n.json"
  if [[ "$n" == 100000 ]]; then
    # Independent binaries, identical compiler/flags, same scoped query
    # harness, A/A2/B. Do not infer absence of regression from a same-binary
    # prepared/unprepared comparison.
    baseline=7fddfa3f5f80b352dd4bec0cade137cabcdef941
    fetch forceply/scidvault "$baseline" "$work/session-baseline"
    # The frozen preintegration harness differs only in its ChessDB trait
    # import. Compare each revision with its own compatible harness.
    python3 - "$work/session-baseline/examples/unprepared_query_bench.rs" "$root/examples/unprepared_query_bench.rs" <<'PYCOMPARE'
import pathlib, sys
a, b = [pathlib.Path(p).read_text() for p in sys.argv[1:]]
b = b.replace("""read::{
        Database as DatabaseContract, OpeningCount, OpeningRows, OpeningStatistics, SearchCount,
    },""", "read::{OpeningCount, OpeningRows, OpeningStatistics, ReadDatabase, SearchCount},")
assert a == b, "session benchmark workload changed"
PYCOMPARE
    (cd "$work/session-baseline" && cargo build --release --locked --example unprepared_query_bench)
    CARGO_TARGET_DIR="$work/session-control-target" cargo build --release --locked --manifest-path "$work/session-baseline/Cargo.toml" --example unprepared_query_bench
    sha256sum "$work/session-baseline/target/release/examples/unprepared_query_bench" "$work/session-control-target/release/examples/unprepared_query_bench" "$root/target/release/examples/unprepared_query_bench" > evidence/unprepared-session-binaries.sha256
    python3 scripts/scale/paired_sessions.py --database "$work/corpus-$n.si4" \
      --baseline "$work/session-baseline/target/release/examples/unprepared_query_bench" \
      --baseline-control "$work/session-control-target/release/examples/unprepared_query_bench" \
      --candidate "$root/target/release/examples/unprepared_query_bench" \
      --output "evidence/unprepared-session-paired-$n.json"
    sha256sum "$work/$n.pgn" "$work/corpus-$n".{si4,sn4,sg4} | sed "s|$work/||" > "evidence/corpus-$n.sha256"
    continue
  fi
  extra=()
  if [[ "${COMPARE_BRETT:-1}" == 1 ]]; then
    extra+=(--driver "brett=$work/brett/target/release/examples/scidvault_compare")
  fi
  sha256sum "$work/$n.pgn" "$work/corpus-$n".{si4,sn4,sg4} | sed "s|$work/||" > "evidence/corpus-$n.sha256"
  python3 scripts/comparison/run.py --database "$work/corpus-$n.si4" --games "$n" --pairs 7 \
    --driver "scidvault=$root/target/release/examples/physical_bench" \
    "${extra[@]}" \
    --driver "scidtopgn=$work/scidtopgn/target/release/examples/scidvault_compare" \
    --driver "chess-scid-rw=$work/chess-scid-rw/target/release/examples/scidvault_compare" \
    --output "evidence/comparison-$n.json"
done
