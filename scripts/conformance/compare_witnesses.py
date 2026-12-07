#!/usr/bin/env python3
"""Independent PGN-tree oracle for all/first witnesses, branch roots and runs."""
import argparse
import hashlib
import json
from pathlib import Path
import chess
import chess.pgn

def expected(game):
    out=[]
    start=game.board()
    target=chess.Board()
    target.push_uci("d2d4")
    target=tuple(target.fen(en_passant="legal").split()[:4])
    def observe(board,ply,runs):
        label=1+(0 if ply==0 else (ply-1+int(start.turn==chess.BLACK))//2)
        eligible=1<=label<=5
        yes=(eligible and len(board.pieces(chess.QUEEN,chess.WHITE))==1,
             eligible and tuple(board.fen(en_passant="legal").split()[:4])==target)
        return tuple((n+1 if hit else 0) for n,hit in zip(runs,yes))
    def emit(board,path,ply,move,runs):
        next_=board.uci(move,chess960=True) if move is not None else "-"
        for clause,(run,minimum) in enumerate(zip(runs,(2,1))):
            if run>=minimum:
                out.append((path,ply,next_,clause,ply-run+1))
    def visit(node,board,path,base,ply,runs):
        runs=observe(board,ply,runs)
        children=node.variations
        emit(board,path,ply,children[0].move if children else None,runs)
        for i,child in enumerate(children):
            branch=path if i==0 else path+(ply-base,i-1)
            if i:
                emit(board,branch,ply,child.move,runs)
            board.push(child.move)
            visit(child,board,branch,base if i==0 else ply,ply+1,runs)
            board.pop()
    visit(game,start.copy(stack=False),(),0,0,(0,0))
    out.sort(key=lambda w:(w[0],w[1],w[2],w[3]))
    return out

def parse(field):
    clause,path,ply,next_,begin=field.split(":")
    return (tuple(map(int,path.split(","))) if path else (),int(ply),next_,int(clause),int(begin))

def main():
    p=argparse.ArgumentParser()
    p.add_argument("native",type=Path)
    p.add_argument("pgn",type=Path)
    p.add_argument("--count",type=int,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    digest=hashlib.sha256()
    totals=[0,0]
    with a.native.open() as actual,a.pgn.open(encoding="utf-8-sig") as source:
        for id in range(a.count):
            game=chess.pgn.read_game(source)
            assert game is not None and not game.errors
            witnesses=expected(game)
            first={}
            for w in witnesses:first.setdefault(w[3],w)
            for mode,want in enumerate((witnesses,sorted(first.values()))):
                line=actual.readline()
                fields=line.rstrip("\n").split("\t")
                assert fields[:2]==[str(id),str(mode)]
                got=list(map(parse,fields[2:]))
                assert got==want,f"record {id}, mode {mode}: witness mismatch ({len(got)} vs {len(want)})"
                totals[mode]+=len(got)
                digest.update(line.encode())
        assert not actual.readline() and chess.pgn.read_game(source) is None
    result={"status":"exact-witness-parity","records":a.count,"all_witnesses":totals[0],"first_witnesses":totals[1],"sha256":digest.hexdigest()}
    a.output.write_text(json.dumps(result,indent=2)+"\n")
    print(result)
if __name__=="__main__":main()
