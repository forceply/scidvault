#!/usr/bin/env python3
"""Independent processes per timed workload, complete output audit outside timing."""
import argparse, hashlib, itertools, json, pathlib, random, statistics, subprocess, tempfile
p=argparse.ArgumentParser()
p.add_argument("--database",required=True); p.add_argument("--arm",action="append",required=True)
p.add_argument("--blocks",type=int,default=30); p.add_argument("--output",required=True)
p.add_argument("--workloads",default="root,e4,sparse,material,mirror,combined,boolean,elo,date,event-date,opening,opening-stats,opening-first,date-opening")
a=p.parse_args()
arms=dict(s.split("=",1) for s in a.arm)
assert len(arms)==len(a.arm) and set(arms) in ({"A","A2","B"},{"A","A2","B","R"})
out=pathlib.Path(a.output);out.mkdir(parents=True,exist_ok=True)
sha=lambda x:hashlib.sha256(x).hexdigest()
files=[pathlib.Path(a.database).with_suffix(s) for s in (".si5",".sn5",".sg5")]
def corpus():return {f.name:sha(f.read_bytes()) for f in files}
identity=corpus()
binaries={k:sha(pathlib.Path(v).read_bytes()) for k,v in arms.items()}
rng=random.Random(20261214)
results={}
perms=list(itertools.permutations(arms))
assert a.blocks % len(perms)==0 or a.blocks==1, "use complete permutation cycles: 30 for 3 arms, 48 for 4"
for workload in a.workloads.split(","):
    audit={}
    for arm,binary in arms.items():
        raw=subprocess.check_output([binary,a.database,workload,"audit"])
        (out/f"{workload}-{arm}.audit.tsv").write_bytes(raw)
        audit[arm]=sha(raw)
    assert len(set(audit.values()))==1,(workload,audit)
    orders=[]
    while len(orders)<a.blocks:
        cycle=perms.copy();rng.shuffle(cycle);orders+=cycle
    rows=[]
    signature=None
    for block,order in enumerate(orders[:a.blocks]):
        for arm in order:
            with tempfile.NamedTemporaryFile() as rss:
                raw=subprocess.check_output(["/usr/bin/time","-f","%M","-o",rss.name,arms[arm],a.database,workload,"time"],text=True)
                rss.seek(0); peak=int(rss.read().decode().strip())
            parsed=[line.split("\t",3) for line in raw.splitlines()]
            assert len(parsed)==3 and all(len(x)==4 for x in parsed)
            values={x[3] for x in parsed};assert len(values)==1
            sig=sha(values.pop().encode())
            if signature is None:signature=sig
            assert signature==sig
            rows.append(dict(block=block,order=list(order),arm=arm,open_ns=int(parsed[0][0]),first_ns=int(parsed[0][1]),warm_ns=[int(x[2]) for x in parsed],signature=sig,peak_rss_kib=peak))
        (out/f"{workload}-raw.json").write_text(json.dumps(rows,indent=2)+"\n")
    summaries={}
    for metric in ("open_ns","first_ns","warm_ns","peak_rss_kib"):
        med=lambda r: statistics.median(r[metric]) if isinstance(r[metric],list) else r[metric]
        by={arm:[med(r) for r in rows if r["arm"]==arm] for arm in arms}
        for arm,vals in by.items():
            ratio=[b/x for x,b in zip(by["A"],vals)]
            boot=sorted(statistics.median(rng.choices(ratio,k=len(ratio))) for _ in range(10000))
            summaries[f"{metric}:{arm}"]=dict(unit="KiB" if metric=="peak_rss_kib" else "ns",median=statistics.median(vals),p95=sorted(vals)[max(0,int(.95*len(vals)+.999)-1)],paired_ratio=statistics.median(ratio),ci95=[boot[250],boot[9749]])
    results[workload]=dict(audit=audit,signature=signature,summary=summaries)
    (out/"summary.json").write_text(json.dumps(dict(corpus=identity,binaries=binaries,blocks=a.blocks,cache_scope="fresh process; OS cache not flushed; first call separate from three repeated same-workload calls",results=results),indent=2)+"\n")
assert identity==corpus()
