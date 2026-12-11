#!/usr/bin/env python3
"""Independent binaries; randomized A/A2/B scoped session regression control."""
import argparse,hashlib,json,random,statistics,subprocess
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("--database",type=Path,required=True)
p.add_argument("--baseline",type=Path,required=True)
p.add_argument("--candidate",type=Path,required=True)
p.add_argument("--baseline-control",type=Path)
p.add_argument("--candidate-arg",action="append",default=[])
p.add_argument("--extra-arm",action="append",default=[])
p.add_argument("--output",type=Path,required=True)
p.add_argument("--pairs",type=int,default=30)
a=p.parse_args()
def sha(path):
    with path.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
family=a.database.suffix[-1]
assert family in ("3","4","5")
source={s:sha(a.database.with_suffix(s)) for s in (".si"+family,".sn"+family,".sg"+family)}
commands={"A":a.baseline,"A2":a.baseline_control or a.baseline,"B":a.candidate}
for extra in a.extra_arm:
    label,path=extra.split("=",1)
    assert label in ("P","Q") and label not in commands
    commands[label]=Path(path)

samples=[];expected=None;rng=random.Random(20261208)
for pair in range(a.pairs):
    modes=list(commands);rng.shuffle(modes)
    for mode in modes:
        j=json.loads(subprocess.check_output([commands[mode],a.database,*(a.candidate_arg if mode=="B" else [])]))
        sig=tuple(j[k] for k in ("digest","matches","event_count"))
        if expected is None:expected=sig
        assert sig==expected,(mode,sig,expected)
        samples.append({"pair":pair,"mode":mode,**j})
summary={}
for field in (k for k in samples[0] if k.endswith("_ns")):
    rows={m:[next(x[field] for x in samples if x["pair"]==i and x["mode"]==m) for i in range(a.pairs)] for m in commands}
    summary[field]={"median_ns":{m:statistics.median(v) for m,v in rows.items()},"AA":statistics.median(b/a for a,b in zip(rows["A"],rows["A2"])),"BA":statistics.median(b/a for a,b in zip(rows["A"],rows["B"])),"p95_ns":{m:sorted(v)[max(0,(95*len(v)+99)//100-1)] for m,v in rows.items()}}
for field,v in summary.items():
    v["paired_ratios"]={m:statistics.median(
        next(x[field] for x in samples if x["pair"]==i and x["mode"]==m) /
        next(x[field] for x in samples if x["pair"]==i and x["mode"]=="A")
        for i in range(a.pairs)) for m in commands}
assert source=={s:sha(a.database.with_suffix(s)) for s in source}
a.output.write_text(json.dumps({"status":"exact-output-fingerprint-parity","candidate_args":a.candidate_arg,"source":source,"binaries":{m:sha(v) for m,v in commands.items()},"samples":samples,"summary":summary},indent=2)+"\n")
