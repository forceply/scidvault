"""Independent SI5 oracle. Canonical UCI uses king-to-rook on castles."""
import argparse,sys,hashlib,json,itertools
from pathlib import Path
import chess,chess.pgn
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"conformance"))
import compare_pgn
def from_native(path):
    meta=[];games=[];game=None
    with path.open() as f:
        for line in f:
            kind,*v=line.rstrip("\n").split("\t")
            if kind=="G":
                assert int(v[0])==len(games)
                game={"names":[],"moves":[],"nags":[],"comments":[],"start":None}
                games.append(game)
            elif kind=="I":meta.append(list(map(int,v)))
            elif kind=="H":game["names"].append(bytes.fromhex(v[1]).decode("utf-8"))
            elif kind=="S":
                game["variant"]=int(v[1])
                game["start"]=chess.Board(v[0],chess960=bool(game["variant"])).shredder_fen()
            elif kind=="M":game["moves"].append(("M",int(v[0]),int(v[1]),v[2]))
            elif kind in ("V","E"):game["moves"].append((kind,int(v[0])))
            elif kind=="N":game["nags"].append((int(v[0]),int(v[1])))
            elif kind=="C":game["comments"].append((int(v[0]),bytes.fromhex(v[1]).decode("utf-8")))
            else:raise ValueError(kind)
    return meta,games
def expected(path):
    with path.open(encoding="utf-8-sig") as f:
        while (g:=chess.pgn.read_game(f)) is not None:
            assert not g.errors,g.errors
            board=g.board()
            game={"names":[g.headers.get(k,"?") for k in ("White","Black","Event","Site","Round")],
                  "moves":[],"nags":[],"comments":[],"start":board.shredder_fen()}
            slot=0
            def annotate(node,i):
                if node.comment:game["comments"].append((i,node.comment))
                game["nags"].extend((i,x) for x in sorted(node.nags))
            annotate(g,0)
            def line(node,b,depth,first=None):
                nonlocal slot
                while node.variations or first is not None:
                    child=node.variations[0] if first is None else first
                    slot+=1;here=slot
                    game["moves"].append(("M",here,depth,b.uci(child.move,chess960=True) if child.move else "0000"))
                    annotate(child,here)
                    if first is None:
                        for alt in node.variations[1:]:
                            slot+=1;game["moves"].append(("V",slot))
                            if alt.starting_comment:game["comments"].append((slot,alt.starting_comment))
                            line(node,b.copy(stack=False),depth+1,alt)
                            game["moves"].append(("E",here))
                    b.push(child.move);node=child;first=None
            line(g,board.copy(),0)
            yield g,game
def date(raw):
    parts=raw.split(".")
    return sum((int(p) if p.isdecimal() else 0)<<s for p,s in zip(parts,(9,5,0)))
def main():
    p=argparse.ArgumentParser();p.add_argument("native",type=Path);p.add_argument("oracle",type=Path);p.add_argument("--output",type=Path,required=True);a=p.parse_args()
    meta,actual=from_native(a.native)
    counts={"records":0,"chess960":0,"moves":0,"comments":0,"nags":0}
    h=hashlib.sha256()
    for i,(got,exp,m) in enumerate(itertools.zip_longest(actual,expected(a.oracle),meta)):
        assert got is not None and exp is not None and m is not None
        g,game=exp
        # GigaChess null Display is 0000 or --, normalize both only.
        got["moves"]=[(*x[:3],"0000") if x[0]=="M" and x[3] in ("--","0000") else x for x in got["moves"]]
        semantic_variant=got.pop("variant")
        got=compare_pgn.canonical(got);game=compare_pgn.canonical(game)
        for k in game:assert game[k]==got[k],(i,k,str(game[k])[:300],str(got[k])[:300])
        assert semantic_variant==int(g.board().chess960),(i,"variant",m[0],semantic_variant,g.headers.get("Variant"))
        assert m[1]==date(g.headers["Date"]),(i,"date")
        if "EventDate" in g.headers:assert m[2]==date(g.headers["EventDate"]),(i,"event date")
        assert m[8]==(sum(1 for _ in g.mainline_moves())&1023),(i,"plies")
        assert m[9]=={"*":0,"1-0":1,"0-1":2,"1/2-1/2":3}[g.headers["Result"]],(i,"score")
        for j,k in enumerate(("WhiteElo","BlackElo")):
            if k in g.headers and g.headers[k].isdecimal():
                assert m[3+j]==int(g.headers[k]) and m[5+j]==0,(i,k)
        counts["records"]+=1;counts["chess960"]+=semantic_variant
        counts["moves"]+=sum(x[0]=="M" for x in got["moves"])
        counts["comments"]+=len(got["comments"]);counts["nags"]+=len(got["nags"])
        h.update(json.dumps([got,m,semantic_variant],sort_keys=True).encode())
    result={"status":"physical-read-diagnostic-parity","counts":counts,"sha256":h.hexdigest()}
    a.output.write_text(json.dumps(result,indent=2)+"\n");print(result)
if __name__=="__main__":main()
