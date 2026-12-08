#!/usr/bin/env python3
"""Independent test oracle (python-chess installed in CI only).
Compare all move/variation slots and comments/NAGs against SCID's PGN export.
No PGN conversion is involved in the production native reader or writer.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import chess
import chess.pgn

def native(path):
    game = None
    with path.open(encoding="utf-8") as f:
        for line in f:
            key, *fields = line.rstrip("\n").split("\t")
            if key == "G":
                if game is not None:
                    yield game
                game = {"names": [], "moves": [], "nags": [], "comments": [], "start": None}
            elif key == "H":
                game["names"].append(bytes.fromhex(fields[1]).decode("utf-8"))
            elif key == "S":
                game["start"] = chess.Board(fields[0]).fen()
            elif key == "M":
                target, depth, move = fields
                game["moves"].append(("M", int(target), int(depth), move))
            elif key in ("V", "E"):
                game["moves"].append((key, int(fields[0])))
            elif key == "N":
                game["nags"].append((int(fields[0]), int(fields[1])))
            elif key == "C":
                value = bytes.fromhex(fields[1]).decode("utf-8")
                if value:
                    game["comments"].append((int(fields[0]), value))
            else:
                raise ValueError(f"unknown native event {key}")
    if game is not None:
        yield game

def pgn(path):
    with path.open(encoding="utf-8-sig") as f:
        while (g := chess.pgn.read_game(f)) is not None:
            if g.errors:
                raise ValueError(f"PGN parse errors: {g.errors}")
            out = {"names": [g.headers.get(k, "?") for k in ("White","Black","Event","Site","Round")],
                   "moves": [], "nags": [], "comments": [], "start":g.board().fen()}
            slot = 0
            def annotate(n, at):
                if n.comment:
                    out["comments"].append((at, n.comment))
                out["nags"].extend((at, int(x)) for x in sorted(n.nags))
            annotate(g, 0)
            def line(node, depth, siblings=True):
                nonlocal slot
                while node.variations:
                    children = node.variations
                    child = children[0]
                    slot += 1
                    current = slot
                    out["moves"].append(("M",current,depth,child.move.uci()))
                    annotate(child,current)
                    if siblings:
                        for alt in children[1:]:
                            slot += 1
                            out["moves"].append(("V",slot))
                            if alt.starting_comment:
                                out["comments"].append((slot,alt.starting_comment))
                            slot += 1
                            out["moves"].append(("M",slot,depth+1,alt.move.uci()))
                            annotate(alt,slot)
                            line(alt,depth+1)
                            out["moves"].append(("E",current))
                    node = child
                    siblings = True
            line(g,0)
            yield out

def canonical(g):
    # PGN parser and official PGN emitter normalize surrounding whitespace
    # and NAG ordering. Exact raw byte preservation is separately tested by
    # the native re-encoder; don't present this as raw comment equality.
    g["comments"] = sorted((i, " ".join(t.split())) for i,t in g["comments"] if t.strip())
    g["nags"] = sorted(g["nags"])
    return g

def main():
    p=argparse.ArgumentParser()
    p.add_argument("native",type=Path)
    p.add_argument("oracle",type=Path)
    p.add_argument("--logical-names", action="store_true", help="compare logical missing roster facts, not native spelling")
    p.add_argument("--count",type=int,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    import itertools
    h=hashlib.sha256()
    counts=collections.Counter()
    missing_spelling_differences=0
    for n,(actual,expected) in enumerate(itertools.zip_longest(native(a.native),pgn(a.oracle))):
        if actual is None or expected is None:
            raise AssertionError(f"record count mismatch at {n}")
        actual,expected=canonical(actual),canonical(expected)
        if a.logical_names:
            for x,y in zip(actual["names"],expected["names"]):
                if x!=y and x in ("","?") and y in ("","?"):
                    missing_spelling_differences+=1
            for row in (actual,expected):
                row["names"]=["?" if x in ("","?") else x for x in row["names"]]
        for k in actual:
            if actual[k]!=expected[k]:
                # no raw private record content in diagnostic errors
                raise AssertionError(f"record {n}: {k} mismatch" + (f"; differing roster positions {[i for i,(x,y) in enumerate(zip(actual[k],expected[k])) if x!=y]}" if k=="names" else ""))
        counts["games"]+=1
        counts["moves"]+=sum(m[0]=="M" for m in actual["moves"])
        counts["variations"]+=sum(m[0]=="V" for m in actual["moves"])
        counts["comments"]+=len(actual["comments"])
        counts["nags"]+=len(actual["nags"])
        h.update(json.dumps(actual,sort_keys=True,ensure_ascii=False).encode()+b"\n")
    if counts["games"]!=a.count:
        raise AssertionError("unexpected count")
    result={"status":"exact-normalized-parity","counts":dict(counts),"sha256":h.hexdigest(),"python_chess":chess.__version__,"logical_names":a.logical_names,"missing_spelling_differences":missing_spelling_differences}
    a.output.write_text(json.dumps(result,indent=2)+"\n")
    print(result)
if __name__=="__main__":
    main()
