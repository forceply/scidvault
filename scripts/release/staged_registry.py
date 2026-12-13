#!/usr/bin/env python3
"""Read-only staging and hosted qualification of ScidVault's exact registry archive."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
FOUNDATION = {
    "gigachess": ("0.5.1", "76dab009047e4e852b204f230fa4eb25ac49e82c", "22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c"),
    "chessdb": ("0.4.0", "86bdaeb75f037595f6a580a410e8b636ea8bb2b3", "414dad2a1bce899dd3c95665aa1a43255601736b22d05b665ea32795d511f119"),
    "chessdb-exec": ("0.4.0", "86bdaeb75f037595f6a580a410e8b636ea8bb2b3", "f5621c91bc37b9afe07a6db670b26c59b5fae70af28036591ce9cf7d5c356d3a"),
    "chessdb-conformance": ("0.4.0", "86bdaeb75f037595f6a580a410e8b636ea8bb2b3", "4f18927bac090b9e799236d9689ad2971c7871d55e55cf2ab738d54f5c44d5f0"),
}
FIXTURE = "scripts/scid5/fixtures/geometry-48130628491/"

def run(*cmd, cwd=ROOT, env=None, capture=False):
    print("+", " ".join(map(str,cmd)), flush=True)
    return subprocess.run(list(map(str,cmd)), cwd=cwd, env=env, check=True,
                          text=True, stdout=subprocess.PIPE if capture else None).stdout

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def dump(path, obj):
    path.write_text(json.dumps(obj, indent=2) + "\n")

def lock_check(path, expected, required=()):
    rows = tomllib.loads(path.read_text())["package"]
    for n in required:
        assert sum(x["name"] == n for x in rows) == 1, (path, n)
    for row in rows:
        n = row["name"]
        if n == "scidvault" and not row.get("source"):
            assert row["version"] == "0.2.0", row
            continue
        if n in expected:
            v, _, h = expected[n]
            assert row["version"] == v and row["checksum"] == h, (path, row)
            assert row["source"] == "registry+https://github.com/rust-lang/crates.io-index", row
        assert not str(row.get("source", "")).startswith("git+"), row

def cargo_env(home, url):
    home.mkdir()
    (home/"config.toml").write_text('[source.crates-io]\nreplace-with = "staged"\n[source.staged]\nregistry = '+json.dumps(url)+'\n')
    env = dict(os.environ, CARGO_HOME=str(home), CARGO_INCREMENTAL="0", CARGO_BUILD_JOBS="2")
    env.pop("CARGO_TARGET_DIR", None)
    env["PATH"] = str(home/"bin")+os.pathsep+env["PATH"]
    return env

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--helper", type=Path, required=True)
    p.add_argument("--foundation", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--mode", choices=["package","platform","msrv","fault","conformance","historical","parser","fuzz","metadata","explorer","query"], required=True)
    p.add_argument("--archive", type=Path)
    p.add_argument("--tier", default="25000")
    p.add_argument("--samples", default="5")
    a=p.parse_args()
    out=a.out.resolve(); out.mkdir(parents=True, exist_ok=True)
    helper=runpy.run_path(str(a.helper.resolve()))
    entries={}; paths={}; expected=dict(FOUNDATION)
    source=run("git","rev-parse","HEAD",capture=True).strip()
    (out/"revision.txt").write_text(source+"\n")
    (out/"compiler.txt").write_text(run("rustc","-vV",capture=True))
    def stage(path, name, version, rev, sha):
        item={"version":version,"source":rev,"sha256":sha}
        entry, vcs, members=helper["archive_record"](path,name,version,item)
        entries[helper["index_path"](name)]=entry
        paths[name,version]=path
        return members
    for n,(v,rev,sha) in FOUNDATION.items():
        stage(a.foundation.resolve()/f"{n}-{v}.crate",n,v,rev,sha)
    for manifest in [ROOT/"Cargo.toml", *ROOT.glob("qualification/*/Cargo.toml")]:
        m=tomllib.loads(manifest.read_text())
        assert "patch" not in m and "replace" not in m, manifest
        lock_check(manifest.with_name("Cargo.lock"),expected)
    if a.archive:
        archive=a.archive.resolve()
        sha=digest(archive)
        receipt=json.loads((archive.parent/"receipt.json").read_text())["scidvault"]
        assert (receipt["version"],receipt["source"],receipt["sha256"],receipt["bytes"]) == ("0.2.0",source,sha,archive.stat().st_size), receipt
        expected["scidvault"]=("0.2.0",source,sha)
        stage(archive,"scidvault","0.2.0",source,sha)
    with tempfile.TemporaryDirectory(prefix="scidvault-registry-") as d, helper["sparse_registry"](entries,paths) as url:
        temp=Path(d)
        env=cargo_env(temp/"source-home",url)
        if a.mode=="package":
            assert not run("git","status","--porcelain",capture=True).strip(), "dirty source"
            for manifest in [ROOT/"Cargo.toml", *ROOT.glob("qualification/*/Cargo.toml")]:
                meta=run("cargo","metadata","--locked","--format-version","1","--manifest-path",manifest,env=env,capture=True)
                dump(out/(manifest.parent.name+"-metadata.json"),json.loads(meta))
            env["CARGO_TARGET_DIR"]=str(temp/"target")
            run("cargo","package","--locked","--no-verify",env=env)
            archive=out/"scidvault-0.2.0.crate"
            shutil.copy2(temp/"target/package/scidvault-0.2.0.crate",archive)
            sha=digest(archive)
            members=stage(archive,"scidvault","0.2.0",source,sha)
            allowed_prefix=("src/","tests/","docs/provenance/",FIXTURE)
            allowed_exact={".cargo_vcs_info.json","Cargo.toml","Cargo.toml.orig","Cargo.lock","README.md","CHANGELOG.md","LICENSE","THIRD_PARTY_NOTICES.md","docs/provenance.md","docs/user-guide.md","docs/benchmarks/upstream/plybyte/LICENSE","docs/benchmarks/upstream/plybyte/README.md"}
            fixture_members={FIXTURE+x for x in ("geometry.si5","geometry.sn5","geometry.sg5","geometry-source.sha256","README.md")}
            assert fixture_members <= set(members), sorted(members)
            assert all(x in allowed_exact or x.startswith(allowed_prefix) for x in members), sorted(members)
            assert {x for x in members if x.startswith(FIXTURE)} == fixture_members
            with tarfile.open(archive) as tar:
                for fname in ("Cargo.toml.orig","Cargo.toml"):
                    m=tomllib.loads(tar.extractfile("scidvault-0.2.0/"+fname).read().decode())
                    assert "patch" not in m and "replace" not in m
                lock=temp/"archive.lock"
                lock.write_bytes(tar.extractfile("scidvault-0.2.0/Cargo.lock").read())
                lock_check(lock,expected,FOUNDATION)
                shutil.copy2(lock,out/"archive.lock")
            dump(out/"member-sha256.json",members)
            dump(out/"receipt.json",{"scidvault":{"version":"0.2.0","source":source,"sha256":sha,"bytes":archive.stat().st_size},"foundation":FOUNDATION,"registry_only":True,"archive_tests":"separate hosted jobs"})
        elif a.mode in ("platform","msrv"):
            assert a.archive
            archive_root=temp/"unpacked"
            archive_root.mkdir()
            with tarfile.open(a.archive.resolve()) as tar:
                tar.extractall(archive_root,filter="data")
            crate=archive_root/"scidvault-0.2.0"
            lock_check(crate/"Cargo.lock",expected,FOUNDATION)
            run("cargo","test","--locked","--release",cwd=crate,env=env)
            if a.mode=="platform":
                run("cargo","clippy","--locked","--all-targets","--","-D","warnings",cwd=crate,env=env)
            else:
                run("cargo","doc","--locked","--no-deps",cwd=crate,env=dict(env,RUSTDOCFLAGS="-D warnings"))
            consumer=temp/"consumer"; (consumer/"src").mkdir(parents=True)
            (consumer/"Cargo.toml").write_text('[package]\nname="scidvault-external-consumer"\nversion="0.0.0"\nedition="2024"\nrust-version="1.88"\n[dependencies]\nscidvault="=0.2.0"\nchessdb={version="=0.4.0",default-features=false}\ngigachess={version="=0.5.1",default-features=false}\n')
            (consumer/"src/main.rs").write_text('''
use chessdb::{query::{ExactPosition, Expr, Query}, read::{Database as _, OpeningCount, OpeningPreparationLimits, PreparedOpeningExplorer}, record::Cancel};
fn main() {
    let path = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let cancel = Cancel::default();
    let db = scidvault::Database::open(&path, scidvault::Options::default(), &cancel).unwrap();
    assert_eq!(db.family(), scidvault::Family::Si5);
    let query = Query::new(Expr::True);
    let board = gigachess::Board::startpos();
    let target = ExactPosition::from_board(&board);
    let prepared = db.read(&cancel, |s| s.prepare_opening(&query, &target, OpeningPreparationLimits::default())).unwrap();
    db.read(&cancel, |s| {
        assert_eq!(s.opening_count(&query,&target)?, s.prepared_opening_count(&prepared)?);
        Ok(())
    }).unwrap();
    println!("SCIDVAULT_EXTERNAL_REGISTRY_CONSUMER_OK");
}
''')
            external=cargo_env(temp/"consumer-home",url)
            run("cargo","run","--release","--",crate/FIXTURE/"geometry.si5",cwd=consumer,env=external)
            lock_check(consumer/"Cargo.lock",expected,("scidvault","chessdb","chessdb-exec","gigachess"))
            shutil.copy2(consumer/"Cargo.lock",out/"consumer.lock")
            (out/"consumer-tree.txt").write_text(run("cargo","tree","--locked",cwd=consumer,env=external,capture=True))
            dump(out/"receipt.json",{"source":source,"archive_sha256":digest(a.archive.resolve()),"registry_only_consumer":True,"archive_tests":True})
        elif a.mode=="fault":
            run("bash","scripts/faults/hosted.sh",env=env)
        elif a.mode=="conformance":
            run("bash","scripts/conformance/hosted.sh",env=env)
        elif a.mode=="historical":
            run("bash","scripts/legacy/hosted.sh",env=env)
        elif a.mode=="parser":
            run("cargo","fmt","--all","--check",env=env)
            run("cargo","clippy","--locked","--all-targets","--","-D","warnings",env=env)
            run("cargo","test","--release","--locked","codec::robustness::generated_parser_inputs_and_scratch_reuse","--","--exact",env=env)
        elif a.mode=="metadata":
            manifest=ROOT/"qualification/metadata/Cargo.toml"
            run("cargo","fmt","--manifest-path",manifest,"--check",env=env)
            run("cargo","clippy","--manifest-path",manifest,"--locked","--all-targets","--","-D","warnings",env=env)
            run("cargo","test","--manifest-path",manifest,"--release","--locked",env=env)
        elif a.mode=="fuzz":
            manifest=ROOT/"qualification/fuzz/Cargo.toml"
            lock=manifest.with_name("Cargo.lock")
            before=digest(lock)
            run("cargo","+nightly-2026-12-01","metadata","--locked","--manifest-path",manifest,"--format-version","1",env=env,capture=True)
            run("cargo","+nightly-2026-12-01","install","cargo-fuzz","--version","0.13.2","--locked",env=env)
            run("python3","qualification/fuzz/seed.py","qualification/fuzz/corpus/native_parsers",env=env)
            with (out/"fuzz.txt").open("w") as log:
                subprocess.run(["cargo","+nightly-2026-12-01","fuzz","run","--fuzz-dir","qualification/fuzz","native_parsers","--","-runs=200000","-max_total_time=180","-max_len=131072","-rss_limit_mb=2048","-timeout=5","-seed=20261208"],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
            assert before==digest(lock), "fuzz changed lockfile"
        elif a.mode in ("explorer","query"):
            if a.mode=="query":
                env["SCID5_BASELINE_REVISION"]="6062f17a25564ad3eb7edeef7793d24fff0decb3"
            run("bash","scripts/scid5/baseline/hosted.sh",a.tier,"prepared-explorer" if a.mode=="explorer" else "query",a.samples,env=env)
        if (ROOT/"evidence").is_dir():
            shutil.copytree(ROOT/"evidence",out/"native",dirs_exist_ok=True)
    print("STAGED_REGISTRY_MODE_PASSED",a.mode,flush=True)

if __name__=="__main__":
    main()
