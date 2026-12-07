#!/usr/bin/env python3
"""Independent Python chess replay. Compare exact per-record memberships
with native ChessDB query execution on all branches and inclusive windows.
"""
import argparse
import hashlib
import re
import json
from pathlib import Path
import chess
import chess.pgn

def exact(board):
    # Independent canonical piece/turn/castling/legal-EP identity.
    return tuple(board.fen(en_passant="legal").split()[:4])

def expected(game):
    start = game.board()
    a = chess.Board()
    a.push_uci("e2e4")
    e4 = exact(a)
    a = chess.Board()
    a.push_uci("d2d4")
    d4 = exact(a)
    flags = [False] * 20
    initial=[game.comment]
    main_comments=[]
    variation_comments=[]
    main_nags=set()
    variation_nags=set()
    # Each recursive frame carries independent branch-local persistence;
    # root-prefix states are copied, not continued across siblings.
    def visit(node, board, ply, main, runs):
        key = exact(board)
        flags[0] |= main and key == e4
        flags[1] |= key == e4
        flags[2] |= key == d4
        flags[3] |= main and key == d4
        # ChessDB numbers the position by the move just played; initial
        # board is labelled with the FEN/relative start number.
        offset = 0 if ply == 0 else (ply - 1 + int(start.turn == chess.BLACK)) // 2
        relative, fen = 1 + offset, start.fullmove_number + offset
        queens = len(board.pieces(chess.QUEEN, chess.WHITE))
        runs = (
            runs[0] + 1 if queens == 0 and 1 <= relative <= 12 else 0,
            runs[1] + 1 if queens == 1 and 1 <= relative <= 10 else 0,
            runs[2] + 1 if main and queens == 1 and 2 <= fen <= 3 else 0,
        )
        flags[6] |= runs[0] >= 3
        flags[7] |= runs[1] >= 4
        flags[8] |= main and queens == 0
        flags[9] |= runs[2] >= 2
        if main and not node.variations:
            flags[10] = board.is_checkmate()
        for j, child in enumerate(node.variations):
            child_main=main and j==0
            if child.starting_comment:
                initial.append(child.starting_comment)
            (main_comments if child_main else variation_comments).append(child.comment)
            (main_nags if child_main else variation_nags).update(child.nags)
            board.push(child.move)
            visit(child, board, ply + 1, main and j == 0, runs)
            board.pop()
    visit(game, start.copy(stack=False), 0, True, (0, 0, 0))
    flags[4] = flags[1] and flags[2]
    flags[5] = not flags[2]
    all_comments=initial+main_comments+variation_comments
    nags=main_nags|variation_nags
    contains=lambda comments,text:any(text.casefold() in c.casefold() for c in comments)
    flags[11]=any(all_comments)
    flags[12]=contains(initial,"café")
    flags[13]=3 in variation_nags
    flags[14]=14 in main_nags
    flags[15]=contains(variation_comments,"branch") and contains(initial,"start")
    flags[16]=5 not in nags
    flags[17]=contains(all_comments,"eval") and flags[2]
    flags[18]=any(re.search(r"(?<!\w)move(?!\w)",c,re.I) for c in main_comments)
    flags[19]=1 in nags or 5 in variation_nags
    return sum(int(v) << i for i, v in enumerate(flags))

def main():
    p = argparse.ArgumentParser()
    p.add_argument("native",type=Path)
    p.add_argument("pgn",type=Path)
    p.add_argument("--count",type=int,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    h=hashlib.sha256()
    counts=[0]*20
    n=0
    with a.native.open() as native,a.pgn.open(encoding="utf-8-sig") as source:
        for n,line in enumerate(native,1):
            idx,actual=map(int,line.split())
            assert idx==n-1
            game=chess.pgn.read_game(source)
            assert game is not None and not game.errors, f"invalid oracle record {idx}"
            value=expected(game)
            assert actual==value, f"record {idx}: query mask mismatch {actual ^ value:#x}"
            for i in range(len(counts)):counts[i]+=bool(actual & (1<<i))
            h.update(f"{idx}\t{actual}\n".encode())
        assert n==a.count and chess.pgn.read_game(source) is None
    result={"status":"exact-membership-parity","records":n,"queries":len(counts),"record_query_checks":n*len(counts),"matches":counts,"sha256":h.hexdigest()}
    a.output.write_text(json.dumps(result,indent=2)+"\n")
    print(result)
if __name__=="__main__":
    main()
