#!/usr/bin/env python3
"""Independent binaries; randomized A/A2/B scoped session regression control."""
import argparse,hashlib,json,random,statistics,subprocess,platform
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument("--database",type=Path,required=True)
p.add_argument("--baseline",type=Path,required=True)
p.add_argument("--candidate",type=Path,required=True)
p.add_argument("--output",type=Path,required=True)
p.add_argument("--pairs",type=int,default=30)
p.add_argument("--seed",type=int,default=20261208)
a=p.parse_args()
assert a.pairs >= 30
def sha(path):
    with path.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
source={s:sha(a.database.with_suffix(s)) for s in (".si4",".sn4",".sg4")}
commands={"A":a.baseline,"A2":a.baseline,"B":a.candidate}
samples=[];expected=None;rng=random.Random(a.seed)
for pair in range(a.pairs):
    modes=list(commands);rng.shuffle(modes)
    for mode in modes:
        j=json.loads(subprocess.check_output([commands[mode],a.database]))
        sig=tuple(j[k] for k in ("digest","matches","event_count"))
        if expected is None:expected=sig
        assert sig==expected,(mode,sig,expected)
        samples.append({"pair":pair,"mode":mode,**j})
def interval(ratios):
    bootstrap = random.Random(96401)
    values = sorted(statistics.median(bootstrap.choices(ratios, k=len(ratios)))
                    for _ in range(5000))
    return [values[125], values[4875]]

summary={}
flags=[];inconclusive=[];aa_drift=[]
for field in (k for k in samples[0] if k.endswith("_ns")):
    rows={m:[next(x[field] for x in samples if x["pair"]==i and x["mode"]==m) for i in range(a.pairs)] for m in commands}
    aa=[b/a for a,b in zip(rows["A"],rows["A2"])]
    ba=[b/a for a,b in zip(rows["A"],rows["B"])]
    aa_ci=interval(aa);ba_ci=interval(ba)
    summary[field]={"median_ns":{m:statistics.median(v) for m,v in rows.items()},
                    "AA":statistics.median(aa),"BA":statistics.median(ba),
                    "AA_ci95":aa_ci,"BA_ci95":ba_ci,
                    "p95_ns":{m:sorted(v)[max(0,(95*len(v)+99)//100-1)] for m,v in rows.items()}}
    if ba_ci[0]>1:flags.append(field)
    elif ba_ci[1]>1:inconclusive.append(field)
    if aa_ci[0]>1 or aa_ci[1]<1:aa_drift.append(field)
assert source=={s:sha(a.database.with_suffix(s)) for s in source}
cpuinfo = Path("/proc/cpuinfo").read_text() if Path("/proc/cpuinfo").is_file() else ""
cpu = {}
for key in ("vendor_id", "model name", "cpu family", "model", "stepping"):
    values = sorted({line.split(":",1)[1].strip() for line in cpuinfo.splitlines()
                     if ":" in line and line.split(":",1)[0].strip()==key})
    cpu[key] = values
a.output.write_text(json.dumps({"seed":a.seed, "machine":platform.machine(), "cpu":cpu, "status":"exact-output-fingerprint-parity","source":source,
    "binaries":{m:sha(v) for m,v in commands.items()},"samples":samples,"summary":summary,
    "flags":flags,"inconclusive":inconclusive,"aa_drift":aa_drift},indent=2)+"\n")
if flags:
    raise SystemExit("Unresolved paired session regressions: "+", ".join(flags))
