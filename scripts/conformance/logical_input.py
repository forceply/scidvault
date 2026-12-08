#!/usr/bin/env python3
"""Independent PGN parser to test-only logical JSONL/moves2 fixture.
This is not part of ScidVault and never converts an existing SCID record.
"""
import argparse,json,sys
from datetime import date as calendar_date
import chess
import chess.pgn

def date(s):
    y,m,d=s.split(".")
    return [int(y) if y.isdecimal() else 0,int(m) if m.isdecimal() else None,int(d) if d.isdecimal() else None]

def encode(board,move):
    if not move:return 0xffff
    # Canonical moves2 encodes castling king-to-rook, regardless of PGN UCI.
    uci=board.uci(move,chess960=True)
    f=chess.parse_square(uci[:2]);t=chess.parse_square(uci[2:4])
    p={None:0,chess.QUEEN:4,chess.ROOK:3,chess.BISHOP:2,chess.KNIGHT:1}[move.promotion]
    return f | t<<6 | p<<12

def line(node,board,first=None):
    initial=node.comment if first is None and node.parent is None else first.starting_comment if first else ""
    out={"initial":[initial] if initial else [],"moves":[]}
    while node.variations or first is not None:
        children=node.variations
        child=children[0] if first is None else first
        alternatives=[line(node,board.copy(stack=False),alt) for alt in children[1:]] if first is None else []
        out["moves"].append({"word":encode(board,child.move),"comments":[child.comment] if child.comment else [],"nags":sorted(child.nags),"alternatives":alternatives})
        board.push(child.move)
        node=child;first=None
    return out

def main():
    p=argparse.ArgumentParser();p.add_argument("pgn");p.add_argument("output");p.add_argument("--scid-utc-date-fallback",action="store_true");a=p.parse_args()
    roster={"White","Black","Event","Site","Round","Date","Result","ECO","WhiteElo","BlackElo","EventDate"}
    ratings={side+kind for side in ("White","Black") for kind in ("USCF","DWZ","ICCF","ECF","Rapid","Rating")}
    imported_utc_dates=0
    with open(a.pgn,encoding="utf-8-sig") as src,open(a.output,"w",encoding="utf-8") as dst:
        while (g:=chess.pgn.read_game(src)) is not None:
            assert not g.errors,g.errors
            h={k:v for k,v in g.headers.items() if k in roster|ratings}
            # Explicit test-input policy: match SCID PGN import for the
            # held-out Lichess corpus, where Date is absent and UTCDate is
            # authoritative for this fixture. Never infer dates in the native
            # logical writer; preserve the original UTCDate tag as well.
            if a.scid_utc_date_fallback and date(h["Date"])==[0,None,None] and "UTCDate" in g.headers:
                y,m,d=date(g.headers["UTCDate"])
                assert y and m and d, "held-out UTCDate must be complete"
                calendar_date(y,m,d)
                h["Date"]=g.headers["UTCDate"]
                imported_utc_dates+=1
            for k in ("Date","EventDate"):
                if k in h:h[k]=date(h[k])
            for k in ratings|{"WhiteElo","BlackElo"}:
                if k in h:
                    if h[k] in ("?", "-"):
                        del h[k]  # Explicit unknown-rating markers, not numeric zero.
                    else:
                        assert h[k].isascii() and h[k].isdecimal(), (k,h[k])
                        h[k]=int(h[k])
            h["tags"]={k:v for k,v in g.headers.items() if k not in roster|ratings|{"FEN","SetUp"}}
            record={"header":h,"fen":g.headers.get("FEN"),"line":line(g,g.board())}
            dst.write(json.dumps(record,ensure_ascii=False,separators=(",",":"))+"\n")
    print(json.dumps({"scid_utc_date_fallback":a.scid_utc_date_fallback,"promoted_utc_dates":imported_utc_dates}),file=sys.stderr)
if __name__=="__main__":main()
