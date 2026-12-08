#!/usr/bin/env python3
"""Independent python-chess first-mainline-occurrence and statistics oracle."""
import argparse
import collections
import hashlib
import json
import chess
import chess.pgn
from logical_input import encode

def position(b):
    return tuple(b.fen(en_passant="legal").split()[:4])

def main():
    p=argparse.ArgumentParser()
    p.add_argument("native")
    p.add_argument("oracle")
    p.add_argument("--output",required=True)
    a=p.parse_args()
    targets={}
    for label,move in (("start",None),("e4","e2e4"),("d4","d2d4")):
        b=chess.Board()
        if move:b.push_uci(move)
        targets[label]=position(b)
    rows={k:[] for k in targets}
    stats={k:collections.defaultdict(lambda:[0]*11) for k in targets}
    with open(a.oracle,encoding="utf-8-sig") as src:
        i=0
        while (g:=chess.pgn.read_game(src)) is not None:
            assert not g.errors
            b=g.board()
            moves=list(g.mainline_moves())
            pending=set(targets)
            for ply in range(len(moves)+1):
                state=position(b)
                for label in sorted(pending):
                    if state!=targets[label]:continue
                    pending.remove(label)
                    word=str(encode(b,moves[ply])) if ply<len(moves) else "-"
                    rows[label].append((i,ply,word))
                    v=stats[label][word]
                    v[0]+=1
                    v[{"1-0":1,"0-1":2,"1/2-1/2":3,"*":6}[g.headers["Result"]]]+=1
                    for j,k in enumerate(("WhiteElo","BlackElo")):
                        rating=g.headers.get(k,"?")
                        if rating.isdecimal() and int(rating)>0:
                            v[7+j]+=int(rating);v[9+j]+=1
                if not pending:break
                if ply<len(moves):b.push(moves[ply])
            i+=1
    actual_rows={k:[] for k in targets}
    actual_stats={k:{} for k in targets}
    totals={}
    with open(a.native,encoding="utf-8") as f:
        for line in f:
            kind,label,*v=line.rstrip("\n").split("\t")
            if kind=="R":actual_rows[label].append((int(v[0]),int(v[1]),v[2]))
            elif kind=="A":
                assert v[0] not in actual_stats[label]
                actual_stats[label][v[0]]=list(map(int,v[1:]))
            elif kind=="T":
                assert label not in totals
                totals[label]=int(v[0])
            else:raise ValueError(kind)
    for label in targets:
        assert actual_rows[label]==rows[label],(label,"rows",len(actual_rows[label]),len(rows[label]))
        assert actual_stats[label]==stats[label],(label,"statistics",actual_stats[label],dict(stats[label]))
        assert totals[label]==len(rows[label]),(label,"total")
    evidence={"status":"exact-opening-parity","records":i,"targets":{k:{"rows":len(rows[k]),"continuations":len(stats[k])} for k in targets},"sha256":hashlib.sha256(json.dumps([rows,stats],sort_keys=True).encode()).hexdigest()}
    with open(a.output,"w") as f:json.dump(evidence,f,indent=2);f.write("\n")
    print(evidence)
if __name__=="__main__":main()
