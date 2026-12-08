#!/usr/bin/env python3
"""Fresh process resource observations, with source and result parity."""
import argparse
import hashlib
import json
import random
import statistics
import subprocess
import tempfile
from pathlib import Path

p=argparse.ArgumentParser()
p.add_argument("--database",type=Path,required=True)
p.add_argument("--binary",type=Path,required=True)
p.add_argument("--output",type=Path,required=True)
a=p.parse_args()
def fingerprint():
    out={}
    for ext in (".si4",".sn4",".sg4"):
        with a.database.with_suffix(ext).open("rb") as f:
            out[ext]=hashlib.file_digest(f,"sha256").hexdigest()
    return out
before=fingerprint()
report={"source":before,"samples":[],"summary":{}}
expected={}
rng=random.Random(20261208)
with tempfile.TemporaryDirectory(prefix="scid-resources-") as temp:
    stat=Path(temp)/"time"
    def run(mode,workers,pair):
        row=json.loads(subprocess.check_output([
            "/usr/bin/time","-f","%M %U %S","-o",str(stat),
            str(a.binary),str(a.database),mode,str(workers)
        ]))
        rss,user,system=stat.read_text().split()
        row.update({"pair":pair,"peak_rss_kib":int(rss),"user_cpu_s":float(user),"system_cpu_s":float(system)})
        key=mode.removeprefix("cancel-")
        sig=(row["count"],row["retained_bytes"])
        if key in expected:assert sig==expected[key],(key,sig,expected[key])
        else:expected[key]=sig
        assert row["cancelled"]==mode.startswith("cancel-")
        report["samples"].append(row)
        a.output.write_text(json.dumps(report,indent=2)+"\n")
    for pair in range(5):
        work=[("open",1)]+[(m,w) for m in ("count","prepare") for w in (1,2,4,8)]
        rng.shuffle(work)
        for m,w in work:run(m,w,pair)
    # Deadline and successful same-handle retry. Do not time this as a
    # normal operation or attribute process RSS to the cancelled prefix.
    for m in ("cancel-count","cancel-prepare"):
        for w in (1,2,4,8):run(m,w,0)
for mode in ("open","count","prepare"):
    for w in (1,2,4,8):
        rows=[r for r in report["samples"] if r["mode"]==mode and r["workers"]==w]
        if rows:
            report["summary"][f"{mode}/{w}"]={k:statistics.median(r[k] for r in rows) for k in ("peak_rss_kib","operation_ns","user_cpu_s","system_cpu_s")}
assert before==fingerprint()
report["source_unchanged"]=True
a.output.write_text(json.dumps(report,indent=2)+"\n")
