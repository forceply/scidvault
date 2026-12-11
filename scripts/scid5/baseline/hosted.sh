#!/usr/bin/env bash
# All third-party code is built in throwaway directories on hosted CI.
set -euo pipefail
root="$PWD"
tier="${1:?tier}"
mode="${2:?core, cpp or alternatives}"
samples="${3:?sample count}"
case "$tier" in 1000|25000|100000|1000000|rich) ;; *) exit 2;; esac
case "$mode" in core|alternatives|cpp|query|prepared-query|parallel-query|moves2|material-query|parallel-prepare|metadata-query) ;; *) exit 2;; esac
work="$(mktemp -d "${RUNNER_TEMP:?}/si5-native-baseline.XXXXXX")"
cleanup() {
    if [[ -d "$work/pinned" ]]; then git worktree remove --force "$work/pinned" || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
mkdir -p evidence
{ rustc -vV; cargo -V; c++ --version; cmake --version; uname -a; lscpu; free -m; df -h "$work"; git rev-parse HEAD; } > evidence/environment.txt
git rev-parse HEAD > evidence/scidvault-revision.txt
fetch() {
    local repo="$1" rev="$2" dest="$3"
    # Explicit propagation is required even when called inside an
    # optional competitor's conditional shell context.
    git init -q "$dest" || return
    git -C "$dest" fetch --depth=1 "https://github.com/$repo.git" "$rev" || return
    git -C "$dest" checkout --detach FETCH_HEAD || return
    test "$(git -C "$dest" rev-parse HEAD)" = "$rev" || return
    printf '%s %s\n' "$repo" "$rev" >> "$root/evidence/reference-revisions.txt"
}
fetch benini/scid 4a0d935680980ef135db089d7292bac18f76b1ca "$work/scid"
cp scripts/scid5/baseline/official.cpp "$work/scid/scidvault_baseline.cpp"
# No modifications to upstream executable source; same CMake source list,
# compiler and release options. Only rename upstream main in the isolated
# adapter target, leaving the producer executable unchanged.
cat >> "$work/scid/CMakeLists.txt" <<'CMAKE'
add_executable(scid_native_bench ${SCID_SRC} scidvault_baseline.cpp)
target_compile_definitions(scid_native_bench PRIVATE main=scid_application_main)
target_include_directories(scid_native_bench PRIVATE ${TCL_INCLUDE_PATH} "${CMAKE_CURRENT_SOURCE_DIR}/src")
target_link_libraries(scid_native_bench PRIVATE polyglot ${CMAKE_THREAD_LIBS_INIT} ${TCL_LIBRARY})
set_property(TARGET scid_native_bench PROPERTY INTERPROCEDURAL_OPTIMIZATION_RELEASE True)
CMAKE
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release
if [[ "$mode" == metadata-query ]]; then
    cmake --build "$work/build" --target scid --parallel 2
    bench=scid5_metadata_bench
    test -n "${SCID5_BASELINE_REVISION:-}"
elif [[ "$mode" == parallel-prepare ]]; then
    cmake --build "$work/build" --target scid --parallel 2
    bench=scid5_parallel_prepare_bench
elif [[ "$mode" == material-query ]]; then
    cmake --build "$work/build" --target scid --parallel 2
    bench=scid5_material_bench
elif [[ "$mode" == moves2 ]]; then
    cmake --build "$work/build" --target scid --parallel 2
    bench=scid5_moves2_bench
elif [[ "$mode" == parallel-query ]]; then
    cmake --build "$work/build" --target scid --parallel 2
    bench=scid5_parallel_bench
elif [[ "$mode" == query || "$mode" == prepared-query || "$mode" == metadata-query ]]; then
    cmake --build "$work/build" --target scid --parallel 2
    bench=scid5_query_bench
    test -n "${SCID5_BASELINE_REVISION:-}"
else
    cmake --build "$work/build" --target scid scid_native_bench --parallel 2
    bench=scid5_native_baseline
fi
bash experiments/room2-giga/prepare.sh
extra_examples=()
if [[ "${ROOM2_PROFILE_BRIDGE:-0}" == 1 ]]; then
    test "$mode" = metadata-query
    extra_examples=(--example scid5_query_bench --example scid5_native_baseline)
fi
cargo build --release --locked --example scid5_research --example "$bench" "${extra_examples[@]}"
baseline_args=()
layout_args=()
if [[ -n "${SCID5_BASELINE_REVISION:-}" ]]; then
    rev="$SCID5_BASELINE_REVISION"
    [[ "$rev" =~ ^[0-9a-f]{40}$ ]] || { echo "baseline must be an exact full commit" >&2; exit 2; }
    git fetch --depth=1 origin "$rev"
    test "$(git rev-parse FETCH_HEAD)" = "$rev"
    git worktree add --detach "$work/pinned" "$rev"
    printf '%s\n' "$rev" > evidence/pinned-baseline-revision.txt
    if [[ "$mode" == query || "$mode" == prepared-query || "$mode" == metadata-query ]]; then
        # Exact identical diagnostic source across all three native arms.
        cp "examples/$bench.rs" "$work/pinned/examples/$bench.rs"
        sha256sum "examples/$bench.rs" > evidence/query-harness.sha256
        cmp "examples/$bench.rs" "$work/pinned/examples/$bench.rs"
    fi
    if [[ "${ROOM2_PROFILE_BRIDGE:-0}" == 1 ]]; then
        for example in scid5_query_bench scid5_native_baseline; do
            cp "examples/$example.rs" "$work/pinned/examples/$example.rs"
            cmp "examples/$example.rs" "$work/pinned/examples/$example.rs"
            sha256sum "examples/$example.rs" >> evidence/query-harness.sha256
        done
    fi
    for arm in A A2; do
        CARGO_TARGET_DIR="$work/$arm-target" cargo build --release --locked --manifest-path "$work/pinned/Cargo.toml" --example "$bench" "${extra_examples[@]}"
        sha256sum "$work/$arm-target/release/examples/$bench" >> evidence/pinned-binaries.sha256
    done
    baseline_args=(--baseline "$work/A-target/release/examples/scid5_native_baseline" --baseline-control "$work/A2-target/release/examples/scid5_native_baseline")
    if [[ "$mode" == metadata-query ]]; then
        layout_args=()
        codegen_arms=("$work/A-target/release/examples/$bench" "$work/A2-target/release/examples/$bench" "$root/target/release/examples/$bench")
        if [[ "${ROOM2_PROFILE_BRIDGE:-0}" == 1 ]]; then
            # P is the frozen source under thin/1, Q is exact E06 under
            # thin/1. A/A2/B keep fat/1. All five share the same runner.
            for control in P Q; do
                manifest="$work/pinned/Cargo.toml"
                if [[ "$control" == Q ]]; then manifest="$root/Cargo.toml"; fi
                CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
                  CARGO_TARGET_DIR="$work/$control-target" cargo build --release --locked \
                  --manifest-path "$manifest" --example "$bench" "${extra_examples[@]}"
                binary="$work/$control-target/release/examples/$bench"
                layout_args+=(--extra-arm "$control=$binary")
                codegen_arms+=("$binary")
            done
            printf '%s\n' "A,A2=accepted/fat1 B=E06/fat1 P=accepted/thin1 Q=E06/thin1" > evidence/profile-bridge-arms.txt
        elif [[ "${ROOM2_LAYOUT_CONTROLS:-0}" == 1 ]]; then
            # Same unchanged source and compiler profile; no source padding.
            # P and Q differ ONLY by experimental compiler/linker settings.
            for control in P Q; do
                case "$control" in
                    P) flags="-C link-arg=-Wl,--sort-section=name" ;;
                    Q) flags="-C llvm-args=-align-all-functions=6" ;;
                esac
                printf '%s\t%s\n' "$control" "$flags" >> evidence/layout-control-flags.tsv
                CARGO_TARGET_DIR="$work/$control-target" RUSTFLAGS="$flags" cargo build --release --locked --manifest-path "$work/pinned/Cargo.toml" --example "$bench" > "evidence/layout-$control-build.log" 2>&1
                binary="$work/$control-target/release/examples/$bench"
                sha256sum "$binary" >> evidence/layout-control-binaries.sha256
                layout_args+=(--extra-arm "$control=$binary")
                codegen_arms+=("$binary")
            done
        fi
        python3 scripts/scid5/diagnostics/room2_codegen.py evidence/room2-codegen "${codegen_arms[@]}"
        python3 scripts/scid5/diagnostics/normalize_codegen.py evidence/room2-codegen
    fi
fi
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
if [[ "$tier" == rich ]]; then
    "$py" scripts/conformance/generate_rich.py "$work/input.pgn" --count 1000
    count=1000
    sha256sum "$work/input.pgn" > evidence/input.sha256
else
    count="$tier"
    curl --fail --location --retry 3 https://database.lichess.org/standard/lichess_db_standard_rated_2015-11.pgn.zst -o "$work/source.zst"
    printf '%s  %s\n' ae64086175cb8b041743572c3694fd9fdd7410a54251b3b112f865ca53279141 "$work/source.zst" | sha256sum -c -
    zstd -dc "$work/source.zst" | "$py" scripts/scid5/scale_prefix.py "$work/input.pgn" evidence/input-projection.json --count "$count"
    rm "$work/source.zst"
fi
db="$work/corpus.si5"
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" create "$work/input.pgn" "$db" SCID5 > evidence/import.txt
test "$(tail -1 evidence/import.txt)" = "$count"
sha256sum "$work/corpus".{si5,sn5,sg5} > "$work/before.sha256"
sed "s|$work/||" "$work/before.sha256" > evidence/source.sha256
wc -c "$work/corpus".{si5,sn5,sg5} > evidence/native-sizes.txt
# Independent physical and owned correctness are established before timing.
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" export "$db" "$work/oracle.pgn" SCID5
extra=(--extended)
if [[ "$tier" == rich ]]; then extra=(); fi
"$root/target/release/examples/scid5_research" "$db" | "$py" scripts/scid5/compare.py /dev/stdin "$work/oracle.pgn" "${extra[@]}" --output evidence/physical-parity.json
"$root/target/release/examples/scid5_research" --owned "$db" | "$py" scripts/scid5/compare.py /dev/stdin "$work/oracle.pgn" "${extra[@]}" --owned --output evidence/owned-parity.json
sha256sum -c "$work/before.sha256"
rm "$work/input.pgn" "$work/oracle.pgn"

if [[ "$mode" == parallel-prepare ]]; then
    sha256sum "$root/target/release/examples/$bench" > evidence/parallel-prepare-binary.sha256
    /usr/bin/time -v "$root/target/release/examples/$bench" "$db" "$samples" > evidence/parallel-prepare.json 2> evidence/parallel-prepare-resources.txt
    sha256sum -c "$work/before.sha256"
    exit 0
fi

if [[ "$mode" == material-query ]]; then
    sha256sum "$root/target/release/examples/$bench" > evidence/material-binary.sha256
    /usr/bin/time -v "$root/target/release/examples/$bench" "$db" "$samples" > evidence/material-query.json 2> evidence/material-resources.txt
    sha256sum -c "$work/before.sha256"
    exit 0
fi

if [[ "$mode" == moves2 ]]; then
    sha256sum "$root/target/release/examples/$bench" > evidence/moves2-binary.sha256
    /usr/bin/time -v "$root/target/release/examples/$bench" "$db" "$samples" > evidence/moves2.json 2> evidence/moves2-resources.txt
    sha256sum -c "$work/before.sha256"
    exit 0
fi

if [[ "$mode" == parallel-query ]]; then
    sha256sum "$root/target/release/examples/$bench" > evidence/parallel-binary.sha256
    /usr/bin/time -v "$root/target/release/examples/$bench" "$db" "$samples" > evidence/parallel-query.json 2> evidence/parallel-resources.txt
    sha256sum -c "$work/before.sha256"
    exit 0
fi

if [[ "$mode" == query || "$mode" == prepared-query || "$mode" == metadata-query ]]; then
    query_args=()
    if [[ "$mode" == prepared-query ]]; then
        query_args=(--candidate-arg=--prepared)
    fi
    "$py" scripts/scale/paired_sessions.py --database "$db" \
        --baseline "$work/A-target/release/examples/$bench" \
        --baseline-control "$work/A2-target/release/examples/$bench" \
        --candidate "$root/target/release/examples/$bench" \
        --output evidence/query-paired.json --pairs "$samples" "${query_args[@]}" "${layout_args[@]}"
    if [[ "${ROOM2_PROFILE_BRIDGE:-0}" == 1 ]]; then
        querybench=scid5_query_bench
        "$py" scripts/scale/paired_sessions.py --database "$db" \
          --baseline "$work/A-target/release/examples/$querybench" \
          --baseline-control "$work/A2-target/release/examples/$querybench" \
          --candidate "$root/target/release/examples/$querybench" \
          --extra-arm "P=$work/P-target/release/examples/$querybench" \
          --extra-arm "Q=$work/Q-target/release/examples/$querybench" \
          --output evidence/full-query-paired.json --pairs 15
        native=scid5_native_baseline
        for workload in header fast-mainline mainline tree; do
            pjson="$("$py" -c 'import json,sys; print(json.dumps([sys.argv[1]]))' "$work/P-target/release/examples/$native")"
            qjson="$("$py" -c 'import json,sys; print(json.dumps([sys.argv[1]]))' "$work/Q-target/release/examples/$native")"
            "$py" scripts/scid5/baseline/paired.py "$db" "evidence/$workload.json" \
              --native-only --native "$root/target/release/examples/$native" \
              --baseline "$work/A-target/release/examples/$native" \
              --baseline-control "$work/A2-target/release/examples/$native" \
              --other "P=$pjson" --other "Q=$qjson" --samples 30 --mode "$workload" \
              --parity evidence/owned-parity.json
        done
        for arm in A A2 P Q; do
            sha256sum "$work/$arm-target/release/examples/"{scid5_query_bench,scid5_native_baseline} >> evidence/profile-bridge-binaries.sha256
        done
        sha256sum "$root/target/release/examples/"{scid5_query_bench,scid5_native_baseline} >> evidence/profile-bridge-binaries.sha256
    fi
    sha256sum -c "$work/before.sha256"
    exit 0
fi

others=()
qt=()
# Optional competitors have individual build/admission outcomes. Failures
# cannot be silently dropped: record the actual build log and status.
attempt() {
    local name="$1"; shift
    if (set -e; "$@") > "evidence/$name-build.log" 2>&1; then
        printf '%s\tbuilt\n' "$name" >> evidence/competitor-builds.tsv
        return 0
    else
        local status=$?
        printf '%s\tbuild-failed-%s\n' "$name" "$status" >> evidence/competitor-builds.tsv
        return 1
    fi
}
build_rust() {
    fetch Fab2bprog/chess-scid-rw 6253187d211ed872a3b545fc251e85fec88dd8f8 "$work/rust-other" || return
    mkdir -p "$work/rust-other/examples"
    cp scripts/scid5/baseline/rust_other.rs "$work/rust-other/examples/scidvault_si5.rs"
    (cd "$work/rust-other" && cargo build --release --locked --no-default-features --example scidvault_si5) || return
    test -x "$work/rust-other/target/release/examples/scidvault_si5" || return
    sha256sum "$work/rust-other/target/release/examples/scidvault_si5" >> evidence/optional-binaries.sha256
}
build_java() {
    fetch asdfjkl/jfxchess 53ae3df62f217fd67cd208cca067dc93dd9376c4 "$work/java" || return
    export PATH="$JAVA_HOME/bin:$PATH"
    java -version || return
    # Compile only the native database classes reachable from the adapter.
    # The pinned GUI has an unrelated missing DividerDragTracker class.
    (cd "$work/java" && mvn -B org.apache.maven.plugins:maven-dependency-plugin:3.8.1:build-classpath -Dmdep.outputFile="$work/java-cp.txt") || return
    cp="$(cat "$work/java-cp.txt")"
    mkdir -p "$work/java-adapter"
    javac --release 21 -cp "$cp" -sourcepath "$work/java/src/main/java" -d "$work/java-adapter" scripts/scid5/baseline/JfxBaseline.java || return
    printf '%s' "$cp:$work/java-adapter" > "$work/java-runtime-cp.txt" || return
    sha256sum "$work/java-adapter/JfxBaseline.class" >> evidence/optional-binaries.sha256 || return
    (cd "$work/java-adapter" && find . -type f -print0 | sort -z | xargs -0 sha256sum) > evidence/jfxchess-classes.sha256
}
build_qt() {
    fetch gillesmaire/mychessbaselib 99d52203848f5829fc412c61c781212ed93e1676 "$work/qt" || return
    mkdir -p "$work/qt-build"
    (cd "$work/qt-build" && qmake6 "$work/qt/lib/lib.pro" CONFIG+=release && make -j2) || return
    c++ -O3 -DNDEBUG -std=c++20 -I"$work/qt/lib" $(pkg-config --cflags Qt6Widgets) scripts/scid5/baseline/official.cpp -L"$work/qt-build" -Wl,-rpath,"$work/qt-build" -lQtScid $(pkg-config --libs Qt6Widgets) -pthread -o "$work/qt-bench" || return
    test -x "$work/qt-bench" || return
    sha256sum "$work/qt-bench" "$work/qt-build/libQtScid.so" >> evidence/optional-binaries.sha256
}
build_libscid() {
    fetch bahmanm/libscid ca7a9c4e9a8aafd57a1f733ef3bdfbc19ece7473 "$work/libscid" || return
    cp scripts/scid5/baseline/libscid.cpp "$work/libscid/capi/scidvault_baseline.cpp"
    cat >> "$work/libscid/capi/CMakeLists.txt" <<'CMAKE'
add_executable(scidvault_libscid_bench scidvault_baseline.cpp)
target_compile_features(scidvault_libscid_bench PRIVATE cxx_std_23)
target_link_libraries(scidvault_libscid_bench PRIVATE LibScid::LibScid)
CMAKE
    cmake -S "$work/libscid/capi" -B "$work/libscid-build" -DCMAKE_BUILD_TYPE=Release -DLIBSCID_SOURCE_ROOT="$work/libscid" -DBUILD_TESTING=OFF -DBUILD_SHARED_LIBS=ON -DLIBSCID_INSTALL=OFF || return
    cmake --build "$work/libscid-build" --target scidvault_libscid_bench --parallel 2 || return
    test -x "$work/libscid-build/scidvault_libscid_bench" || return
    sha256sum "$work/libscid-build/scidvault_libscid_bench" "$work/libscid-build/libscid.so" >> evidence/optional-binaries.sha256
}
argv_json(){ "$py" -c 'import json,sys;print(json.dumps(sys.argv[1:]))' "$@"; }
if [[ "$mode" == alternatives ]]; then
    if attempt chess-scid-rw build_rust; then
        others+=(--other "chess-scid-rw=$(argv_json "$work/rust-other/target/release/examples/scidvault_si5")")
    fi
    if attempt jfxchess build_java; then
        others+=(--other "jfxchess=$(argv_json "$JAVA_HOME/bin/java" -Xmx4096m -cp "$(cat "$work/java-runtime-cp.txt")" JfxBaseline)")
    fi
    if attempt libscid build_libscid; then
        others+=(--other "libscid=$(argv_json "$work/libscid-build/scidvault_libscid_bench")")
    fi
fi
if [[ "$mode" == cpp || "$mode" == alternatives ]]; then
    if attempt qt-scid build_qt; then
        qt+=(--other "qt-scid=$(argv_json "$work/qt-bench")")
    fi
    if [[ "$mode" == cpp && "${#qt[@]}" == 0 ]]; then
        echo "required Qt C++ comparator failed build" >&2
        exit 1
    fi
fi
# Baselines use the actual pinned ScidVault checkout, not a later source
# substituted after ChessDB integration. Retain binary digests.
sha256sum "$root/target/release/examples/scid5_native_baseline" "$work/build/scid_native_bench" > evidence/binaries.sha256
for workload in header mainline fast-mainline tree; do
    args=("${qt[@]}")
    if [[ "$workload" == mainline ]]; then args+=("${others[@]}"); fi
    "$py" scripts/scid5/baseline/paired.py "$db" "evidence/$workload.json" --native "$root/target/release/examples/scid5_native_baseline" --official "$work/build/scid_native_bench" --samples "$samples" --mode "$workload" --parity evidence/owned-parity.json "${baseline_args[@]}" "${args[@]}"
    if [[ "$mode" == cpp ]]; then
        "$py" -c 'import json,sys; d=json.load(open(sys.argv[1])); assert "official" in d["admitted"] and "qt-scid" in d["admitted"], d["excluded"]' "evidence/$workload.json"
    fi
    sha256sum -c "$work/before.sha256"
done
