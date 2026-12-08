#!/usr/bin/env python3
"""Explicit benchmark-only projection to a common representable SCID4 corpus.
Retain source prefix digest; normalize Site only. No production conversion.
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

def main():
    p=argparse.ArgumentParser()
    p.add_argument("output",type=Path)
    p.add_argument("receipt",type=Path)
    p.add_argument("--count",type=int,default=1000000)
    a=p.parse_args()
    assert a.count>0
    source=hashlib.sha256();projected=hashlib.sha256()
    names={k:set() for k in (b"White",b"Black",b"Event",b"Site",b"Round")}
    original_sites=set()
    limits={b"Player":1048575,b"Event":524287,b"Site":524287,b"Round":262143}
    roster=re.compile(rb'^\[(White|Black|Event|Site|Round) "(.*)"\]\r?\n?$')
    n=0;changed=0;site_rows=0
    with a.output.open("wb") as out:
        for line in sys.stdin.buffer:
            if line.startswith(b'[Event "'):n+=1
            if not 0<n<=a.count:continue
            source.update(line)
            if match:=roster.fullmatch(line):
                k,value=match.groups()
                if k==b"Site":
                    original_sites.add(value)
                    site_rows+=1
                    normalized=b'https://lichess.org'
                    if value!=normalized:changed+=1
                    value=normalized
                    line=b'[Site "'+value+b'"]\n'
                names[k].add(value)
                assert len(value)<=255,(k,"name exceeds native width")
            projected.update(line)
            out.write(line)
    assert n>a.count,(n,a.count)
    assert site_rows==a.count,(site_rows,a.count)
    counts={b"Player":len(names[b"White"]|names[b"Black"]),**{k:len(names[k]) for k in (b"Event",b"Site",b"Round")}}
    for k,v in counts.items():assert v<=limits[k],(k,v,limits[k])
    receipt={"records":a.count,"source_prefix_sha256":source.hexdigest(),"projected_pgn_sha256":projected.hexdigest(),"original_distinct_sites":len(original_sites),"site_name_limit":limits[b"Site"],"normalized_site_rows":changed,"projected_unique_names":{k.decode():v for k,v in counts.items()},"projection":"Only Site tags normalized to https://lichess.org; all remaining source bytes retained. Benchmark corpus, not a fidelity claim about original URLs."}
    a.receipt.write_text(json.dumps(receipt,indent=2)+"\n")
    print(receipt)
if __name__=="__main__":main()
