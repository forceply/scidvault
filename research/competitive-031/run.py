# SPDX-License-Identifier: MIT
import argparse, hashlib, json, math, os, pathlib, statistics, subprocess, time
P=pathlib.Path
a=argparse.ArgumentParser()
for k in ("native","official-query","official","family","db","work","out","event"): a.add_argument("--"+k,required=True)
a.add_argument("--count",type=int,required=True);a.add_argument("--pairs",type=int,default=3);a.add_argument("--reps",type=int,default=7);a.add_argument("--scidtopgn");a.add_argument("--chess-rw");a.add_argument("--certified",action="store_true");a.add_argument("--query-only",action="store_true")
x=a.parse_args();work=P(x.work);work.mkdir(parents=True,exist_ok=True)
here=P(__file__).parent
def sha(p):
    with open(p,"rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()
def timed(argv,label):
    stdout=work/"stdout";stderr=work/"stderr"; start=time.perf_counter_ns()
    with stdout.open("wb") as o,stderr.open("wb") as e:
        p=subprocess.Popen(argv,stdout=o,stderr=e)
        _,status,usage=os.wait4(p.pid,0); p.returncode=os.waitstatus_to_exitcode(status)
    r={"wall_ns":time.perf_counter_ns()-start,"rss_kib":usage.ru_maxrss,"exit":p.returncode}
    if p.returncode: r["error"]=stderr.read_text(errors="replace")[-4000:];r["stdout"]=stdout.read_text(errors="replace")[-1000:];print(label,r,flush=True);return r
    for line in reversed(stdout.read_text(errors="replace").splitlines()):
        try:r["result"]=json.loads(line);break
        except ValueError:pass
    print(label, "ok", round(r["wall_ns"]/1e9,3),flush=True);return r
def stats(v):
    return {"median_ns":statistics.median(v),"p95_ns":sorted(v)[math.ceil(len(v)*.95)-1],"n":len(v)}
q=[]
for i in range(x.pairs):
    b=work/f"query-{i}";b.mkdir(exist_ok=True);r={}
    (b/"native").mkdir();(b/"official").mkdir();(b/"certified").mkdir()
    arms=[("native",[x.native,"query",x.db,str(b/"native"),x.event,str(x.reps)]),("official",[x.official_query,x.family,x.db,str(b/"official"),x.event,str(x.reps)])]
    if x.certified: arms.append(("certified",[x.native,"query",x.db,str(b/"certified"),x.event,str(x.reps),"certified"]))
    for name,cmd in arms[i%len(arms):]+arms[:i%len(arms)]: r[name]=timed(cmd,name)
    r["ordered_ids"]={}
    for label in ["all","event","elo2500","root","e4","sicilian"]:
        n=b/"native"/f"native-{label}.ids";o=b/"official"/f"official-{label}.ids";c=b/"certified"/f"native-{label}.ids"
        if n.exists() and o.exists():r["ordered_ids"][label]={"native":sha(n),"official":sha(o),"equal":sha(n)==sha(o),"certified":sha(c) if c.exists() else None,"certified_equal":c.exists() and sha(c)==sha(o)}
    q.append(r)
    for directory in b.iterdir():
        for f in directory.iterdir(): f.unlink()
        directory.rmdir()
    b.rmdir()
P(x.out).with_name("query-partial.json").write_text(json.dumps(q,indent=2)+"\n")
exports={}
for mode,selection in ([] if x.query_only else [("full","all"),("selected100",",".join(str(1+i*(x.count-1)//99) for i in range(100)))]):
    runs=[];arms=["native","official"]+["chess-rw"]*bool(x.chess_rw)+["scidtopgn"]*bool(x.scidtopgn and x.family=="SCID4")
    for i in range(x.pairs):
        r={}
        for name in arms[i%len(arms):]+arms[:i%len(arms)]:
            out=work/"out.pgn"
            if name=="native": cmd=[x.native,"export",x.db,str(out),selection]
            elif name=="official": cmd=[x.official,str(here/"official_export.tcl"),x.family,x.db,str(out),selection]
            elif name=="chess-rw": cmd=[x.chess_rw,x.family,x.db,str(out),selection]
            else: cmd=[x.scidtopgn,"export",str(P(x.db).with_suffix("")),"-o",str(out)]+([] if selection=="all" else ["--games",selection])
            result=timed(cmd,f"{mode}/{name}");r[name]=result
            if out.exists():
                result["bytes"]=out.stat().st_size;result["sha256"]=sha(out)
                result["semantic_audit"]=timed([x.native,"semantic",str(out)],f"audit/{mode}/{name}")
                out.unlink()
        runs.append(r)
    comparisons={}
    for name in arms:
        sem=[b[name].get("semantic_audit",{}).get("result") for b in runs]
        ref=[b["official"].get("semantic_audit",{}).get("result") for b in runs]
        comparisons[name]={"semantic_parity":[bool(s and t and s==t) for s,t in zip(sem,ref)],
            "domains":{k:[bool(s and t and s.get(k)==t.get(k)) for s,t in zip(sem,ref)] for k in ["mainline_sha256","body_sha256","roster_sha256","extra_tags_sha256","full_sha256"]},
            "wall":stats([b[name]["wall_ns"] for b in runs])}
    exports[mode]={"raw":runs,"comparisons":comparisons}
    P(x.out).with_name("export-partial.json").write_text(json.dumps(exports,indent=2)+"\n")
query_summary={}
for label in ["all","browse_all","event","elo2500","root","e4","sicilian"]+[f"{p}_{l}" for p in ["opening","prepared"] for l in ["root","e4","sicilian"]]:
    vals=[]
    for b in q:
        n=b["native"].get("result",{}).get("results",{}).get(label);o=b["official"].get("result",{}).get("results",{}).get("all" if label=="browse_all" else label);c=b.get("certified",{}).get("result",{}).get("results",{}).get(label)
        if n and o:
            base=label.split("_")[-1]
            vals.append({"same_output":n["output"]==o["output"],"same_ordered_ids":b["ordered_ids"].get(base,{}).get("equal",False),"native":stats(n["samples_ns"]),"official":stats(o["samples_ns"]),"native_first_ns":n["first_ns"],"official_first_ns":o["first_ns"],"native_prep_ns":n.get("preparation_ns"),"official_prep_ns":o.get("preparation_ns"),"certified":stats(c["samples_ns"]) if c else None,"certified_first_ns":c["first_ns"] if c else None,"certified_prep_ns":c.get("preparation_ns") if c else None,"certified_same_output":bool(c and c["output"]==o["output"]),"certified_same_ordered_ids":b["ordered_ids"].get(base,{}).get("certified_equal",False)})
    query_summary[label]=vals
P(x.out).write_text(json.dumps({"family":x.family,"records":x.count,"position_numbering":"Relative, all-window Mainline, standard-start corpus","query_raw":q,"query_summary":query_summary,"exports":exports,"notes":"Fresh process order rotated; OS cache state not controlled. Query RSS includes untimed verification; export RSS includes entire process. Rank only equal outputs and ordered IDs; disclose full semantic mismatch. No speed claim generated automatically."},indent=2)+"\n")

