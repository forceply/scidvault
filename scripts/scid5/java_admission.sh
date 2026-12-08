#!/usr/bin/env bash
# Qualify only the reachable JFXChess database classes, never its GUI.
set -euo pipefail
root="$PWD"
work="$(mktemp -d "${RUNNER_TEMP:?}/si5-java.XXXXXX")"
trap 'rm -rf "$work"' EXIT
mkdir -p evidence
export JAVA_HOME=/usr/lib/jvm/java-21-openjdk-amd64
export PATH="$JAVA_HOME/bin:$PATH"
fetch() {
    local repo="$1" rev="$2" dest="$3"
    git init -q "$dest"
    git -C "$dest" fetch --depth=1 "https://github.com/$repo.git" "$rev"
    git -C "$dest" checkout --detach FETCH_HEAD
    test "$(git -C "$dest" rev-parse HEAD)" = "$rev"
    printf '%s %s\n' "$repo" "$rev" >> evidence/reference-revisions.txt
}
{ java -version; javac -version; rustc -vV; c++ --version; uname -a; lscpu; free -m; git rev-parse HEAD; } > evidence/environment.txt 2>&1
fetch asdfjkl/jfxchess 53ae3df62f217fd67cd208cca067dc93dd9376c4 "$work/java"
# The pinned repository's unrelated GUI currently refers to absent
# DividerDragTracker. Build reachable native database classes directly.
(cd "$work/java" && mvn -B org.apache.maven.plugins:maven-dependency-plugin:3.8.1:build-classpath -Dmdep.outputFile="$work/cp.txt") > evidence/java-dependencies.log 2>&1
mkdir -p "$work/classes"
cp="$(cat "$work/cp.txt")"
javac --release 21 -cp "$cp" -sourcepath "$work/java/src/main/java" -d "$work/classes" scripts/scid5/baseline/JfxBaseline.java > evidence/java-build.log 2>&1
(cd "$work/classes" && find . -type f -print0 | sort -z | xargs -0 sha256sum) > evidence/java-class-digests.txt
fetch benini/scid 4a0d935680980ef135db089d7292bac18f76b1ca "$work/scid"
cp scripts/scid5/baseline/official.cpp "$work/scid/scidvault_baseline.cpp"
cat >> "$work/scid/CMakeLists.txt" <<'CMAKE'
add_executable(scid_native_bench ${SCID_SRC} scidvault_baseline.cpp)
target_compile_definitions(scid_native_bench PRIVATE main=scid_application_main)
target_include_directories(scid_native_bench PRIVATE ${TCL_INCLUDE_PATH} "${CMAKE_CURRENT_SOURCE_DIR}/src")
target_link_libraries(scid_native_bench PRIVATE polyglot ${CMAKE_THREAD_LIBS_INIT} ${TCL_LIBRARY})
set_property(TARGET scid_native_bench PROPERTY INTERPROCEDURAL_OPTIMIZATION_RELEASE True)
CMAKE
cmake -S "$work/scid" -B "$work/build" -DCMAKE_BUILD_TYPE=Release
cmake --build "$work/build" --target scid scid_native_bench --parallel 2
cargo build --release --locked --example scid5_research --example scid5_native_baseline
python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --disable-pip-version-check chess==1.11.2
py="$work/venv/bin/python"
"$py" scripts/conformance/generate_rich.py "$work/input.pgn" --count 1000
db="$work/corpus.si5"
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" create "$work/input.pgn" "$db" SCID5 | tee evidence/import.txt
test "$(tail -1 evidence/import.txt)" = 1000
sha256sum "$work/corpus".{si5,sn5,sg5} > "$work/source.sha256"
sed "s|$work/||" "$work/source.sha256" > evidence/source.sha256
"$work/build/scid" "$root/scripts/conformance/oracle.tcl" export "$db" "$work/oracle.pgn" SCID5
"$root/target/release/examples/scid5_research" --owned "$db" | "$py" scripts/scid5/compare.py /dev/stdin "$work/oracle.pgn" --owned --output evidence/owned-parity.json
argv="$("$py" -c 'import json,sys;print(json.dumps(sys.argv[1:]))' "$JAVA_HOME/bin/java" -Xmx4096m -cp "$work/classes:$cp" JfxBaseline)"
"$py" scripts/scid5/baseline/paired.py "$db" evidence/mainline.json --native "$root/target/release/examples/scid5_native_baseline" --official "$work/build/scid_native_bench" --mode mainline --samples 30 --parity evidence/owned-parity.json --other "jfxchess=$argv"
sha256sum -c "$work/source.sha256"
"$py" -c 'import json; d=json.load(open("evidence/mainline.json")); assert "jfxchess" in d["admitted"],d["verification"]["jfxchess"]'
