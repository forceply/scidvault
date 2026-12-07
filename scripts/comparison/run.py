#!/usr/bin/env python3
"""Linux diagnostic comparison: native opens + decode yielding mainline moves.
Not a full logical-record or independent performance qualification gate."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import tempfile

def sha(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def measure(exe, path, cwd):
    # wait4 measures only this child, not cumulative children usage.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        p = subprocess.Popen([str(exe), str(path)], cwd=cwd, stdout=out, stderr=err)
        _, status, usage = os.wait4(p.pid, 0)
        p.returncode = os.waitstatus_to_exitcode(status)
        if p.returncode:
            err.seek(0)
            raise RuntimeError(f"adapter failed ({p.returncode}): {err.read(2000)!r}")
        out.seek(0)
        result = json.load(out)
        result["peak_rss_kib"] = usage.ru_maxrss
        return result

def verify(exe, path, cwd):
    with tempfile.TemporaryFile() as f:
        subprocess.run([str(exe), str(path), "verify"], cwd=cwd, stdout=f, check=True)
        f.seek(0)
        h = hashlib.sha256()
        n = 0
        for line in f:
            h.update(b" ".join(line.lower().split()) + b"\n")
            n += 1
        return {"sha256": h.hexdigest(), "games": n}

def summary(rows, key):
    v = sorted(x[key] for x in rows)
    return {"median": statistics.median(v), "p95": v[(95*len(v)+99)//100-1],
            "min": v[0], "max": v[-1], "stdev": statistics.stdev(v)}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--database", type=Path, required=True)
    p.add_argument("--games", type=int, required=True)
    p.add_argument("--driver", action="append", required=True)
    p.add_argument("--pairs", type=int, default=7)
    p.add_argument("--output", type=Path, required=True)
    a=p.parse_args()
    if a.pairs < 5 or a.games < 1: p.error("need at least 5 pairs and positive game count")
    drivers={name:Path(path).resolve() for name,path in (x.split("=",1) for x in a.driver)}
    if len(drivers)!=len(a.driver): p.error("duplicate driver")
    src=a.database.resolve()
    suffixes=["si4","sn4","sg4"]
    fingerprints={s:sha(src.with_suffix("."+s)) for s in suffixes}
    report={"schema":1,"status":"incomplete","workload":"native-decode-mainline-projection",
            "scope":"Different internal representations and validation levels; not complete logical record parity",
            "cache":"warm filesystem, fresh process; per-driver first run before cached auxiliary state",
            "machine":{"platform":platform.platform(),"cpu":platform.processor(),"cores":os.cpu_count()},
            "corpus":fingerprints,"games":a.games,"pairs":a.pairs,"drivers":{}}
    a.output.parent.mkdir(parents=True,exist_ok=True)
    try:
        with tempfile.TemporaryDirectory(prefix="scidvault-comparison-") as tmp:
            root=Path(tmp)
            paths={}
            for name,exe in drivers.items():
                if not name.replace("-","").isalnum(): p.error("invalid driver label")
                d=root/name
                d.mkdir()
                for s in suffixes: shutil.copyfile(src.with_suffix("."+s),d/("corpus."+s))
                paths[name]=d/"corpus.si4"
                report["drivers"][name]={"binary_sha256":sha(exe),"samples":[]}
            for name,exe in drivers.items():
                d=paths[name].parent
                r=report["drivers"][name]
                r["first_run"]=measure(exe,paths[name],d)
                r["verification"]=verify(exe,paths[name],d)
                if r["verification"]["games"] != a.games: raise ValueError(f"{name}: wrong number of verified games")
                r["auxiliary_bytes"]=sum(x.stat().st_size for x in d.iterdir() if x.is_file() and x.name not in {"corpus."+s for s in suffixes})
            for i in range(a.pairs):
                order=list(drivers)
                # rotate and reverse to reduce fixed order bias
                shift=i%len(order)
                order=order[shift:]+order[:shift]
                if i%2: order.reverse()
                for name in order:
                    r=measure(drivers[name],paths[name],paths[name].parent)
                    if r["games"] != a.games: raise ValueError(f"{name}: game count mismatch")
                    report["drivers"][name]["samples"].append(r)
            for name,r in report["drivers"].items():
                r["summary"]={key:summary(r["samples"],key) for key in ("open_ns","scan_ns","peak_rss_kib")}
                r["counts_consistent"]=all(x["mainline"]==r["first_run"]["mainline"] and x["all_moves"]==r["first_run"]["all_moves"] for x in r["samples"])
                if not r["counts_consistent"]: raise ValueError(f"{name}: inconsistent decoded counts")
                if any(sha(paths[name].with_suffix("."+s)) != fingerprints[s] for s in suffixes): raise ValueError(f"{name}: source copy changed")
            report["mainline_parity"]=(len({r["verification"]["sha256"] for r in report["drivers"].values()})==1 and len(drivers)>1)
            report["mainline_count_parity"]=len({r["first_run"]["mainline"] for r in report["drivers"].values()})==1
            report["full_tree_counts"]={name:r["first_run"]["all_moves"] for name,r in report["drivers"].items()}
            report["status"]="diagnostic" if len(drivers)==1 else ("mainline-parity" if report["mainline_parity"] and report["mainline_count_parity"] else "mismatch")
            if report["status"]=="mismatch": raise ValueError("mainline move stream mismatch; no comparative claim")
    finally:
        if any(sha(src.with_suffix("."+s))!=fingerprints[s] for s in suffixes):
            report["status"]="source-mutated"
        a.output.write_text(json.dumps(report,indent=2)+"\n")
    if report["status"]=="source-mutated": raise SystemExit("source mutated")
    print(json.dumps({name:r.get("summary") for name,r in report["drivers"].items()},indent=2))

if __name__=="__main__": main()
