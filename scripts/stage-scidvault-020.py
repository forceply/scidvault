#!/usr/bin/env python3
"""Rehearse exact ScidVault archive against the accepted foundation bytes.
No publication and no upstream source overrides. Only public synthetic fixture
data already present in the admitted clean-room source is packaged.
"""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import tarfile
import tomllib

ROOT=Path(__file__).resolve().parents[1]
FOUNDATION="86bdaeb75f037595f6a580a410e8b636ea8bb2b3"
EXPECTED={
 "gigachess":("0.5.1","76dab009047e4e852b204f230fa4eb25ac49e82c","22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c"),
 "chessdb":("0.4.0",FOUNDATION,"414dad2a1bce899dd3c95665aa1a43255601736b22d05b665ea32795d511f119"),
 "chessdb-exec":("0.4.0",FOUNDATION,"f5621c91bc37b9afe07a6db670b26c59b5fae70af28036591ce9cf7d5c356d3a"),
 "chessdb-conformance":("0.4.0",FOUNDATION,"4f18927bac090b9e799236d9689ad2971c7871d55e55cf2ab738d54f5c44d5f0"),
}
FIXTURE="scripts/scid5/fixtures/geometry-48130628491"

def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument("--foundation",required=True,type=Path)
 p.add_argument("--helpers",required=True,type=Path)
 p.add_argument("--scratch",required=True,type=Path)
 p.add_argument("--evidence",required=True,type=Path)
 p.add_argument("--verified-input",type=Path)
 p.add_argument("--rust",default="1.97.1")
 a=p.parse_args()
 spec=importlib.util.spec_from_file_location("unified",a.helpers.resolve())
 u=importlib.util.module_from_spec(spec);spec.loader.exec_module(u)
 scratch=a.scratch.resolve();scratch.mkdir(parents=True,exist_ok=False)
 out=a.evidence.resolve();out.mkdir(parents=True,exist_ok=False)
 paths,entries,manifest={}, {}, {}
 sha=u.run("git","rev-parse","HEAD",cwd=ROOT,capture=True).strip()
 u.require(not u.run("git","status","--porcelain","--untracked-files=no",cwd=ROOT,capture=True).strip(),"dirty tracked source")
 u.require("patch" not in tomllib.loads((ROOT/"Cargo.toml").read_text()),"source patch")
 central=json.loads((a.foundation/"receipt.json").read_text())
 u.require(central["qualification"]["source"]==FOUNDATION and central["qualification"]["registry_only"],"foundation identity")
 archives=out/"archives";archives.mkdir()
 def add(path,name,version,item):
  entry,_,_=u.archive_record(path,name,version,item)
  dest=archives/path.name;shutil.copyfile(path,dest)
  paths[name,version]=dest;entries[u.index_path(name)]=entry
  manifest[name]={**item,"archive":dest.name,"bytes":dest.stat().st_size}
 for name,(v,s,h) in EXPECTED.items():
  item=central[name]
  u.require((item["version"],item["source"],item["sha256"])==(v,s,h),name)
  add(a.foundation/"archives"/item["archive"],name,v,item)
 def check_lock(path,names):
  lock=tomllib.loads(path.read_text())
  for name in names:
   chosen=[x for x in lock["package"] if x["name"]==name]
   u.require(len(chosen)==1 and chosen[0]["checksum"]==manifest[name]["sha256"] and chosen[0]["source"].startswith("registry+"),(path,name,chosen))
 check_lock(ROOT/"Cargo.lock",EXPECTED)
 def environment(url,label):
  home=scratch/label;home.mkdir()
  (home/"config.toml").write_text('[source.crates-io]\nreplace-with="staged"\n[source.staged]\nregistry='+json.dumps(url)+'\n')
  env={**os.environ,"CARGO_HOME":str(home),"CARGO_TARGET_DIR":str(scratch/"target"),"CARGO_INCREMENTAL":"0","CARGO_BUILD_JOBS":"2","RUSTUP_TOOLCHAIN":a.rust}
  for k in tuple(env):
   if k.startswith("CARGO_REGISTRY") or k.startswith("CARGO_SOURCE"):env.pop(k)
  return env
 with u.sparse_registry(entries,paths) as url:
  if a.verified_input:
   previous=json.loads((a.verified_input/"receipt.json").read_text())
   u.require(previous["source"]==sha and previous["passed"],"previous staged source")
   item=previous["packages"]["scidvault"]
   add(a.verified_input/"archives"/item["archive"],"scidvault","0.2.0",item)
  else:
   env=environment(url,"packager")
   u.run("cargo","package","--locked","--no-verify",cwd=ROOT,env=env)
   archive=scratch/"target/package/scidvault-0.2.0.crate"
   add(archive,"scidvault","0.2.0",{"version":"0.2.0","source":sha,"sha256":hashlib.sha256(archive.read_bytes()).hexdigest()})
  audit=u.cross_archive_lock_audit(paths,manifest)
  (out/"cross-archive-locks.json").write_text(json.dumps(audit,indent=2)+"\n")
  u.require(audit["passed"],audit["mismatches"])
  # Actual archived tests include the minimal already-public synthetic fixture.
  archive=paths["scidvault","0.2.0"]
  with tarfile.open(archive) as tar:
   names=tar.getnames()
   for suffix in ("geometry.si5","geometry.sn5","geometry.sg5","geometry-source.sha256","README.md"):
    u.require("scidvault-0.2.0/"+FIXTURE+"/"+suffix in names,("missing synthetic fixture",suffix))
   tar.extractall(scratch,filter="data")
  archived=scratch/"scidvault-0.2.0"
  fixture=archived/FIXTURE
  for line in (fixture/"geometry-source.sha256").read_text().splitlines():
   h,n=line.split()
   u.require(hashlib.sha256((fixture/n).read_bytes()).hexdigest()==h,n)
  env=environment(url,"archive-test-home")
  u.run("cargo","test","--locked","--lib",cwd=archived,env=env)
  u.run("cargo","test","--locked","--test","public_driver_020",cwd=archived,env=env)
  if a.rust=="1.88.0":
   u.run("cargo","doc","--locked","--no-deps",cwd=archived,env={**env,"RUSTDOCFLAGS":"-D warnings"})
  consumer=scratch/"external";(consumer/"tests").mkdir(parents=True)
  (consumer/"Cargo.toml").write_text('[package]\nname="scidvault-registry-consumer"\nversion="0.0.0"\nedition="2024"\nrust-version="1.88"\n[dependencies]\n'+''.join(f'{n}="={manifest[n]["version"]}"\n' for n in (*EXPECTED,"scidvault")))
  (consumer/"tests/public_driver_020.rs").write_bytes((archived/"tests/public_driver_020.rs").read_bytes())
  shutil.copytree(fixture,consumer/FIXTURE)
  env=environment(url,"external-home")
  u.run("cargo","generate-lockfile",cwd=consumer,env=env)
  check_lock(consumer/"Cargo.lock",(*EXPECTED,"scidvault"))
  u.run("cargo","test","--locked",cwd=consumer,env=env)
  (out/"consumer.lock").write_bytes((consumer/"Cargo.lock").read_bytes())
  (out/"consumer-tree.txt").write_text(u.run("cargo","tree","--locked","-e","normal,build",cwd=consumer,env=env,capture=True))
 receipt={"source":sha,"foundation_run":49159261751,"packages":manifest,"passed":True,"registry_only":True,"archive_tests":True,"external_consumer":True,"rust":a.rust,"publication":False}
 (out/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
 print("SCIDVAULT_STAGED_REGISTRY_OK",sha)
if __name__=="__main__":main()
