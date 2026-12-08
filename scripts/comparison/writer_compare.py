#!/usr/bin/env python3
"""Native-to-native streaming comparison; independent SCID reopen.
Never rank a driver whose measured output fails the semantic contract."""
import argparse,hashlib,itertools,json,random,statistics,subprocess,tempfile
from pathlib import Path
import chess.pgn
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"conformance"))
from compare_pgn import pgn_game,canonical
def sha(p):
    with p.open("rb") as f:return hashlib.file_digest(f,"sha256").hexdigest()
def files(index):
    return {ext:sha(index.with_suffix(ext)) for ext in (".si4",".sn4",".sg4")}
def semantic_rows(path):
    # One independent parse per game; preserve exactly the previous
    # comparison fields and normalization rules.
    with path.open(encoding="utf-8-sig") as f:
        while (g:=chess.pgn.read_game(f)) is not None:
            row=canonical(pgn_game(g))
            row["names"]=[v or "?" for v in row["names"]]
            h=dict(g.headers)
            for k in ("FEN","SetUp","ScidFlags"):h.pop(k,None)
            for k in ("White","Black","Event","Site","Round"):
                if h.get(k) in ("","?"):h[k]="?"
            row["headers"]=h
            # JSON-compatible exact values (tuples become arrays).
            yield json.loads(json.dumps(row,ensure_ascii=False))

def compare(ref,actual):
    mismatches={};n=0
    with ref.open(encoding="utf-8") as f:
        for a,b in itertools.zip_longest(map(json.loads,f),semantic_rows(actual)):
            n+=1
            if a is None or b is None:
                mismatches["record_count"]=mismatches.get("record_count",0)+1;continue
            for field in ("names","moves","start","nags","comments","headers"):
                if a[field]!=b[field]:mismatches[field]=mismatches.get(field,0)+1
    return {"records_compared":n,"mismatches":mismatches,"equal":not mismatches}
def main():
    p=argparse.ArgumentParser()
    p.add_argument("--source",type=Path,required=True);p.add_argument("--count",type=int,required=True)
    p.add_argument("--oracle",type=Path,required=True);p.add_argument("--tcl",type=Path,required=True)
    p.add_argument("--native",type=Path,required=True);p.add_argument("--brett",type=Path,required=True)
    p.add_argument("--output",type=Path,required=True);p.add_argument("--pairs",type=int,default=7)
    a=p.parse_args();assert a.pairs>=5
    before=files(a.source)
    report={"source":before,"records":a.count,"pairs":a.pairs,"samples":[],"drivers":{}}
    def save():
        a.output.write_text(json.dumps(report,indent=2)+"\n")
    def export(index,out):
        r=subprocess.run([a.oracle,a.tcl,"export",index,out],capture_output=True,text=True,check=True)
        assert int(r.stdout.strip().splitlines()[-1])==a.count
    with tempfile.TemporaryDirectory(prefix="writer-pair-") as t:
        t=Path(t);source_pgn=t/"source.pgn";export(a.source,source_pgn)
        # Precompute only the independent reference, outside timing; keep
        # it on disk to bound memory and avoid repeated reference parsing.
        ref=t/"reference.jsonl"
        with ref.open("w",encoding="utf-8") as f:
            count=0
            for row in semantic_rows(source_pgn):
                f.write(json.dumps(row,ensure_ascii=False)+"\n");count+=1
            assert count==a.count
        source_pgn.unlink()
        rng=random.Random(20261208);commands={"scidvault":a.native,"brett":a.brett}
        for pair in range(a.pairs):
            order=list(commands);rng.shuffle(order)
            for name in order:
                dest=t/f"{pair}-{name}"
                # Process peak RSS includes input open, copy and writer
                # finalization. Linux GNU time, separate from timed interval.
                rss=t/"rss"
                run=subprocess.run(["/usr/bin/time","-f","%M","-o",rss,commands[name],a.source,dest],capture_output=True,text=True)
                row={"pair":pair,"driver":name,"exit":run.returncode}
                if run.returncode==0:
                    row.update(json.loads(run.stdout));row["peak_rss_kib"]=int(rss.read_text().strip())
                    row["output_hashes"]=files(dest/"database.si4")
                    try:
                        out=t/"reopened.pgn";export(dest/"database.si4",out)
                        row["semantic"]=compare(ref,out)
                        out.unlink()
                        assert row["records"]==a.count
                    except (ValueError,AssertionError,subprocess.CalledProcessError) as e:
                        row["semantic"]={"equal":False,"error":type(e).__name__}
                else:
                    row["diagnostic"]=run.stderr[-2000:]
                report["samples"].append(row);save()
                # Only remove our uniquely created temporary output.
                import shutil
                if dest.exists():shutil.rmtree(dest)
    assert files(a.source)==before
    report["source_unchanged"]=True
    for name in ("scidvault","brett"):
        rows=[r for r in report["samples"] if r["driver"]==name]
        ok=all(r.get("semantic",{}).get("equal",False) for r in rows)
        report["drivers"][name]={"all_outputs_equal":ok}
        if all(r["exit"]==0 for r in rows):
            for field in ("open_ns","copy_ns","bytes","peak_rss_kib"):
                report["drivers"][name]["median_"+field]=statistics.median(r[field] for r in rows)
    report["performance_comparable"]=all(v["all_outputs_equal"] for v in report["drivers"].values())
    save()
    # Own strict writer must pass. Competitor fidelity failures are
    # evidence and prohibit speed ranking, not a reason to discard data.
    assert report["drivers"]["scidvault"]["all_outputs_equal"],"native writer semantic mismatch"
if __name__=="__main__":main()
