#!/usr/bin/env python3
"""Deterministic synthetic SI4 index/namebase-only benchmark, no game bodies.
Only for header query diagnostics; not a valid complete SCID database."""
import argparse
from pathlib import Path
import random

def main():
    p=argparse.ArgumentParser()
    p.add_argument("directory",type=Path)
    a=p.parse_args()
    root=a.directory
    root.mkdir(parents=True,exist_ok=True)
    rng=random.Random(20261208)
    tables=[[f'Player {i:04d}' for i in range(1000)],
            [f'Event {i:03d}' for i in range(16)],['Site'],['Round']]
    raw=bytearray(36);raw[:8]=b'Scid.sn\0'
    for k,t in enumerate(tables):raw[12+3*k:15+3*k]=len(t).to_bytes(3,'big')
    for t in tables:
        for i,v in enumerate(t):
            b=v.encode();raw.extend(i.to_bytes(2,'big'));raw.extend([1,len(b)])
            if i:raw.append(0)
            raw.extend(b)
    with (root/'fixture.sn4').open('xb') as f:f.write(raw)
    raw=bytearray(182);raw[:8]=b'Scid.si\0';raw[8:10]=(400).to_bytes(2,'big')
    raw[14:17]=(100000).to_bytes(3,'big')
    for i in range(100000):
        w,b,e=(0,1,0) if i==0 else (rng.randrange(1000),rng.randrange(1000),rng.randrange(16))
        if i%10==0:w=0
        if i%20==0:b=1
        if i%3==0:e=0
        r=bytearray(47)
        r[10:12]=w.to_bytes(2,'big');r[12:14]=b.to_bytes(2,'big');r[15:17]=e.to_bytes(2,'big')
        r[25:29]=((2010+i%20)<<9).to_bytes(4,'big')
        if i%17==0:r[8]=8
        raw.extend(r)
    with (root/'fixture.si4').open('xb') as f:f.write(raw)
if __name__=="__main__":main()
