#!/usr/bin/env python3
"""Exact player/either-color and event result-list parity; paired processes.
Brett open may include automatic sidecar build, reported separately from warm.
Only public, ASCII, uniquely resolved keys are used in this benchmark.
"""
import argparse
import hashlib
import json
import shutil
import statistics
import subprocess
import tempfile
from pathlib import Path

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--database",type=Path,required=True)
    p.add_argument("--native",type=Path,required=True)
    p.add_argument("--brett",type=Path,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    native=a.native.resolve()
    brett=a.brett.resolve()
    source=a.database.resolve()
    def hashes(path):
        return {s:hashlib.file_digest(path.with_suffix("."+s).open("rb"),"sha256").hexdigest() for s in ("si4","sn4","sg4")}
    before=hashes(source)
    names=subprocess.check_output([native,source,"choose"],text=True).splitlines()
    assert len(names)==2
    report={"status":"incomplete","corpus":before,"scope":"Exact ASCII name, materialized ordered active record IDs; index build/open/resolve measured separately","workloads":{}}
    with tempfile.TemporaryDirectory() as tmp:
        base=Path(tmp)
        paths={}
        for driver in ("native","brett"):
            dest=base/driver
            dest.mkdir()
            paths[driver]=dest/"data.si4"
            for suffix in ("si4","sn4","sg4"):
                shutil.copyfile(source.with_suffix("."+suffix),paths[driver].with_suffix("."+suffix))
        for kind,value in zip(("player","event"),names):
            assert value.isascii() and value.strip()==value and value not in ("","?")
            commands={mode:[native,paths["native"],kind,value,mode] for mode in ("shared","resolved","csr")}
            commands["brett"]=[brett,paths["brett"],kind,value]
            rows={m:[] for m in commands}
            expected=None
            for round_ in range(7):
                modes=list(commands)
                modes=modes[round_%len(modes):]+modes[:round_%len(modes)]
                if round_%2:modes.reverse()
                for m in modes:
                    j=json.loads(subprocess.check_output(commands[m],text=True))
                    ids=j.pop("ids")
                    assert ids==sorted(set(ids))
                    if m!="brett":assert j["resolved_ids"]==1
                    if expected is None:expected=ids
                    assert ids==expected,f"{kind}: {m} exact ID parity failed"
                    rows[m].append(j)
            report["workloads"][kind]={"matches":len(expected),"ids_sha256":hashlib.sha256(json.dumps(expected).encode()).hexdigest(),"modes":rows,
                "median_query_ns":{m:statistics.median(statistics.median(r["samples_ns"]) for r in rr) for m,rr in rows.items()}}
        assert all(hashes(path)==before for path in paths.values())
        report["brett_auxiliary_bytes"]=sum(x.stat().st_size for x in paths["brett"].parent.iterdir() if x.suffix not in (".si4",".sn4",".sg4"))
    assert hashes(source)==before
    report["status"]="exact-result-parity"
    a.output.write_text(json.dumps(report,indent=2)+"\n")
    print({k:v["median_query_ns"] for k,v in report["workloads"].items()})
if __name__=="__main__":
    main()
