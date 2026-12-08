#!/usr/bin/env python3
"""Same source, independently built baseline/candidate, rotated A/A/B.
The hash control verifies every mainline move, not just aggregate counts.
Performance observations are not automatically accepted on a noisy runner.
"""
import argparse, hashlib, json, random, statistics, subprocess
from pathlib import Path

def sha(p):
    with p.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()

def verify(cmd):
    h=hashlib.sha256();records=0
    with subprocess.Popen([*map(str,cmd),"verify"],stdout=subprocess.PIPE) as proc:
        for line in proc.stdout:
            h.update(line);records+=1
        assert proc.wait()==0
    return {"sha256":h.hexdigest(),"records":records}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--database",type=Path,required=True)
    p.add_argument("--baseline",type=Path,required=True)
    p.add_argument("--candidate",type=Path,required=True)
    p.add_argument("--games",type=int,required=True)
    p.add_argument("--output",type=Path,required=True)
    p.add_argument("--pairs",type=int,default=30)
    p.add_argument("--window-only",action="store_true")
    a=p.parse_args()
    assert a.pairs>=5
    before={s:sha(a.database.with_suffix(s)) for s in (".si4",".sn4",".sg4")}
    report={"status":"incomplete","corpus":before,"games":a.games,"workloads":{},"pairs":a.pairs,"window_only":a.window_only}
    workloads=[("file_backed_bench",["window"])]
    if not a.window_only:workloads.insert(0,("physical_bench",[]))
    for name,extra in workloads:
        old=a.baseline/name;new=a.candidate/name
        fingerprints={"baseline":sha(old),"candidate":sha(new)}
        commands={"A":[old,a.database,*extra],"A2":[old,a.database,*extra],"B":[new,a.database,*extra]}
        v={k:verify(commands[k]) for k in ("A","B")}
        assert v["A"]==v["B"] and v["A"]["records"]==a.games
        samples=[];rng=random.Random(20261208)
        counts=None
        for pair in range(a.pairs):
            modes=list(commands);rng.shuffle(modes)
            for mode in modes:
                j=json.loads(subprocess.check_output(commands[mode]))
                c=tuple(j[x] for x in ("games","mainline","all_moves"))
                assert c[0]==a.games
                if counts is None:counts=c
                assert counts==c
                samples.append({"pair":pair,"mode":mode,**j})
        summary={}
        for field in ("open_ns","scan_ns"):
            rows={m:[next(x[field] for x in samples if x["pair"]==i and x["mode"]==m) for i in range(a.pairs)] for m in commands}
            summary[field]={"medians_ns":{m:statistics.median(v) for m,v in rows.items()},
                "p95_ns":{m:sorted(v)[(95*len(v)+99)//100-1] for m,v in rows.items()},
                "AA_ratio":statistics.median(b/a for a,b in zip(rows["A"],rows["A2"])),
                "BA_ratio":statistics.median(b/a for a,b in zip(rows["A"],rows["B"])),
                "paired_ratios":[b/a for a,b in zip(rows["A"],rows["B"])]}
        report["workloads"][name]={"binaries":fingerprints,"verification":v,"counts":counts,"samples":samples,"summary":summary}
        a.output.write_text(json.dumps(report,indent=2)+"\n")
    assert {s:sha(a.database.with_suffix(s)) for s in before}==before
    report["status"]="exact-parity-with-paired-performance-evidence"
    a.output.write_text(json.dumps(report,indent=2)+"\n")
if __name__=="__main__":main()
