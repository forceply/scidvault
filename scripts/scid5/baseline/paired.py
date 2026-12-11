"""Same-runner native read comparison, identical result sink and parity gate."""
import argparse, hashlib, json, random, statistics, subprocess
from pathlib import Path


def sha(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()


def main():
    p=argparse.ArgumentParser()
    p.add_argument("database",type=Path)
    p.add_argument("output",type=Path)
    p.add_argument("--native",required=True)
    p.add_argument("--official")
    p.add_argument("--native-only",action="store_true")
    p.add_argument("--baseline")
    p.add_argument("--baseline-control")
    p.add_argument("--other",action="append",default=[],help="name=JSON argv")
    p.add_argument("--samples",type=int,choices=[5,10,30],default=30)
    p.add_argument("--mode",choices=["header","mainline","tree","fast-mainline"],required=True)
    p.add_argument("--parity",type=Path,required=True)
    a=p.parse_args()
    assert bool(a.baseline)==bool(a.baseline_control)
    assert bool(a.official)!=a.native_only
    if a.baseline:
        arms={"A":[a.baseline],"A2":[a.baseline_control],"B":[a.native]}
    else:
        arms={"A":[a.native],"A2":[a.native]}
    if a.official: arms["official"]=[a.official]
    for s in a.other:
        name,argv=s.split("=",1); arms[name]=json.loads(argv)
    before={ext:sha(a.database.with_suffix(ext)) for ext in (".si5",".sn5",".sg5")}
    report={"status":"incomplete","scope":a.mode,"cache":"fresh processes; warmed filesystem; includes runtime initialization within open; excludes process launch",
            "source":before,"arms":arms,"samples":[],"verification":{},
            "control": "independently compiled baseline binaries" if a.baseline else "same-binary A/A2 baseline diagnostic",
            "scope_detail": {
                "header":"32 scalar native fields and five exact raw names; no bodies",
                "mainline":"mainline UCI from decoded records; some external readers decode mainline only",
                "fast-mainline":"official GameView versus current ScidVault validated borrowed traversal; same output, different validation scope",
                "tree":"owned tree, all branch moves, nonempty comments, ordered NAGs; not a full logical metadata or validation equivalence claim"
            }[a.mode]}
    stable_keys=["records","moves","comments","nags","variations","digest"]
    admitted={}
    expected=None
    parity=json.loads(a.parity.read_text())
    assert parity["status"]=="physical-read-diagnostic-parity"
    report["independent_receipt"]=parity
    rss=a.output.with_suffix(".rss")
    def save():a.output.write_text(json.dumps(report,indent=2)+"\n")
    def run(arm):
        r=subprocess.run(["/usr/bin/time","-f","%M","-o",str(rss),*arms[arm],str(a.database),a.mode],capture_output=True,text=True)
        result={"arm":arm,"exit":r.returncode}
        if r.returncode==0:
            try:
                result.update(json.loads(r.stdout.strip().splitlines()[-1]))
                result["peak_rss_kib"]=int(rss.read_text().strip())
                result["total_ns"]=result["open_ns"]+result["scan_ns"]
            except Exception as ex:result["error"]=str(ex)
        else:result["error"]=r.stderr[-3000:]
        return result
    for arm in arms:
        v=run(arm); report["verification"][arm]=v; save()
        if "error" not in v and v.get("exit")==0:
            stable=tuple(v[k] for k in stable_keys)
            if expected is None:
                expected=stable
                assert stable[0]==a.database.stat().st_size//56==parity["counts"]["records"]
                if a.mode in ("mainline","fast-mainline"):
                    assert stable[1]==parity["counts"]["mainline"], (stable,parity)
                elif a.mode=="tree":
                    assert stable[1]==parity["counts"]["moves"] and stable[3]==parity["counts"]["nags"], (stable,parity)
            if stable==expected:
                admitted[arm]=arms[arm]
            else:v["error"]="output mismatch"
        save()
        if arm in ("A","A2","B","official","P","Q"):
            assert arm in admitted,(arm,v,expected)
    report["admitted"]=list(admitted)
    report["excluded"]={arm:report["verification"][arm].get("error","not admitted") for arm in arms if arm not in admitted}
    save()
    rng=random.Random(198960)
    for round_no in range(5):
        order=list(admitted)*(a.samples//5);rng.shuffle(order)
        for arm in order:
            v=run(arm);v["round"]=round_no
            report["samples"].append(v);save()
            assert "error" not in v and v["exit"]==0,(arm,v)
            assert tuple(v[k] for k in stable_keys)==expected,(arm,v,expected)
    report["summary"]={}
    report["paired_scan_ratios"]={}

    for arm in admitted:
        report["summary"][arm]={}
        for key in ("open_ns","scan_ns","total_ns","peak_rss_kib"):
            values=sorted(x[key] for x in report["samples"] if x["arm"]==arm)
            assert len(values)==a.samples
            report["summary"][arm][key]={"median":statistics.median(values),
                    "p95":values[(95*len(values)+99)//100-1],"p99":values[-1],
                    "min":values[0],"max":values[-1]}
        ratios=[]
        for r in range(5):
            med=lambda name: statistics.median(x["scan_ns"] for x in report["samples"] if x["arm"]==name and x["round"]==r)
            ratios.append(med(arm)/med("A"))
        report["paired_scan_ratios"][arm]={"ratios":ratios,"median":statistics.median(ratios)}
    assert before=={ext:sha(a.database.with_suffix(ext)) for ext in before}
    report["status"]="matched-output-native-baseline-diagnostics"
    save()
    rss.unlink(missing_ok=True)


if __name__=="__main__":main()
