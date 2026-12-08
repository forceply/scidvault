#!/usr/bin/env python3
"""Independent complete logical writer checks beyond the move-tree oracle."""
import argparse,hashlib,json
from pathlib import Path
import chess.pgn

def rows(path):
    with path.open("rb") as f:
        h=f.read(182)
        assert h[:8]==b"Scid.si\0" and int.from_bytes(h[8:10],"big")==400
        count=int.from_bytes(h[14:17],"big")
        for _ in range(count):
            r=f.read(47)
            assert len(r)==47
            yield r
        assert not f.read(1)

def row_fields(r):
    return {"start_promotion_flags":r[8]&7,"counts_and_result":r[21:23].hex(),
            "eco_date_ratings":r[23:33].hex(),"material":r[34:37].hex(),
            "plies_and_home_pawns":r[37:47].hex()}

def headers(path):
    with path.open(encoding="utf-8-sig") as f:
        while (g:=chess.pgn.read_game(f)) is not None:
            assert not g.errors
            # SCID may choose an equivalent canonical FEN string or emit
            # SetUp automatically. Board equality is checked independently.
            yield {k:v for k,v in g.headers.items() if k not in ("SetUp","FEN","ScidFlags")}

def main():
    p=argparse.ArgumentParser()
    p.add_argument("reference_index",type=Path)
    p.add_argument("native_index",type=Path)
    p.add_argument("reference_pgn",type=Path)
    p.add_argument("native_pgn",type=Path)
    p.add_argument("--count",type=int,required=True)
    p.add_argument("--output",type=Path,required=True)
    a=p.parse_args()
    import itertools
    h=hashlib.sha256();n=0
    for i,(ref,actual) in enumerate(itertools.zip_longest(rows(a.reference_index),rows(a.native_index))):
        assert ref is not None and actual is not None
        fields=row_fields(ref);got=row_fields(actual)
        for k in fields:
            assert fields[k]==got[k],f"record {i}: {k} mismatch {fields[k]} != {got[k]}"
        offset=int.from_bytes(actual[:4],"big")
        length=int.from_bytes(actual[4:6],"big")|((actual[6]&128)<<9)
        assert offset//131072==(offset+length-1)//131072
        h.update(json.dumps(got,sort_keys=True).encode())
        n+=1
    assert n==a.count
    n=0
    missing_spellings=0
    for i,(ref,actual) in enumerate(itertools.zip_longest(headers(a.reference_pgn),headers(a.native_pgn))):
        assert ref is not None and actual is not None
        # Logical roster facts only: both empty and '?' represent Missing.
        # Native physical byte comparisons remain in the separate gate.
        for k in ("White","Black","Event","Site","Round"):
            if ref.get(k)!=actual.get(k) and ref.get(k) in ("","?") and actual.get(k) in ("","?"):
                missing_spellings+=1
                ref[k]=actual[k]="?"
        assert ref==actual,f"record {i}: header difference {sorted(set(ref)^set(actual))}; differing values {[k for k in ref.keys() & actual.keys() if ref[k]!=actual[k]]}"
        h.update(json.dumps(actual,sort_keys=True,ensure_ascii=False).encode())
        n+=1
    assert n==a.count
    result={"status":"exact-index-summary-and-header-parity","records":n,"sha256":h.hexdigest(),"logical_missing_spelling_differences":missing_spellings,"excluded_index_fields":["stored-line optimization","source-local IDs","file offsets","nonsemantic flags"],"excluded_pgn_headers":["FEN (separate board oracle)","SetUp","ScidFlags (separate native flags)"]}
    a.output.write_text(json.dumps(result,indent=2)+"\n")
    print(result)
if __name__=="__main__":main()
