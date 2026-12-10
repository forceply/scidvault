#!/usr/bin/env python3
"""Fail closed until the actual native registry release is qualified."""
import json, os, pathlib, subprocess, tomllib
root=pathlib.Path(__file__).resolve().parents[1]
os.chdir(root)
manifest=tomllib.loads((root/"Cargo.toml").read_text())
package=manifest["package"]
version=package["version"]
assert package["name"]=="scidvault"
assert package.get("publish") is not False,"Development manifest is deliberately nonpublishable"
assert not manifest.get("patch")
for table in ("dependencies","dev-dependencies","build-dependencies"):
    for name,dep in manifest.get(table,{}).items():
        assert not isinstance(dep,dict) or ("git" not in dep and "path" not in dep),(table,name)
lock=tomllib.loads((root/"Cargo.lock").read_text())
for p in lock["package"]:
    assert p["name"]=="scidvault" or p.get("source","").startswith("registry+https://github.com/rust-lang/crates.io-index"),p
sha=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
assert sha==os.environ["GITHUB_SHA"]
if os.environ["PUBLISH"]=="true":
    assert os.environ["GITHUB_REPOSITORY"]=="forceply/scidvault"
    assert os.environ["GITHUB_REF"]=="refs/tags/v"+version
    subprocess.run(["git","merge-base","--is-ancestor",sha,"refs/remotes/origin/main"],check=True)
required={"rust-checks.yml","independent-conformance.yml","historical-scid3.yml",
          "final-contract-session.yml","comparative-native.yml","native-codec-runtime.yml",
          "metadata-projection.yml","codec-robustness.yml","large-native.yml",
          "native-interchange.yml","coverage-fuzz.yml","native-resources.yml"}
runs=json.loads(os.environ["NATIVE_RUNS"])
assert set(runs)==required
for workflow,run in runs.items():
    assert str(run).isdigit()
    j=json.loads(subprocess.check_output(["gh","api",f"repos/forceply/scidvault/actions/runs/{run}"],text=True))
    assert j["head_sha"]==sha and j["path"]==".github/workflows/"+workflow and j["conclusion"]=="success",(workflow,run)
with open(os.environ["GITHUB_OUTPUT"],"a") as f:f.write("version="+version+"\n")
