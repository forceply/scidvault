"""Independent SI5 oracle. Canonical UCI uses king-to-rook on castles."""
import argparse,sys,hashlib,json,itertools
from pathlib import Path
import chess,chess.pgn
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"conformance"))
import compare_pgn
def from_native(path):
    """One record at a time, including from a pipe; bounded corpus memory."""
    game=None
    meta=None
    records=0
    with path.open() as f:
        for line in f:
            kind,*v=line.rstrip("\n").split("\t")
            if kind=="G":
                if game is not None:
                    assert meta is not None and game["start"] is not None
                    yield game,meta
                assert int(v[0])==records
                records+=1
                game={"names":[],"moves":[],"nags":[],"comments":[],"start":None,"tags":[]}
                meta=None
            elif kind=="I":
                assert game is not None and meta is None
                meta=list(map(int,v))
            elif kind=="H":game["names"].append(bytes.fromhex(v[1]).decode("utf-8"))
            elif kind=="T":
                game["tags"].append((int(v[0]), bytes.fromhex(v[1]), bytes.fromhex(v[2])))
            elif kind=="S":
                game["variant"]=int(v[1])
                game["start"]=chess.Board(v[0],chess960=bool(game["variant"])).shredder_fen()
            elif kind=="M":game["moves"].append(("M",int(v[0]),int(v[1]),v[2]))
            elif kind in ("V","E"):game["moves"].append((kind,int(v[0])))
            elif kind=="N":game["nags"].append((int(v[0]),int(v[1])))
            elif kind=="C":game["comments"].append((int(v[0]),bytes.fromhex(v[1]).decode("utf-8")))
            else:raise ValueError(kind)
    if game is not None:
        assert meta is not None and game["start"] is not None
        yield game,meta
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
COMMON_TAGS = ("WhiteCountry", "BlackCountry", "Annotator", "PlyCount", "EventDate",
               "Opening", "Variation", "Setup", "Source", "SetUp")
RATING_TAGS = ("Elo", "Rating", "Rapid", "ICCF", "USCF", "DWZ", "ECF")
STRUCTURAL_TAGS = {"White", "Black", "Event", "Site", "Round", "Date", "Result",
                   "EventDate", "ECO", "Variant", "FEN", "SetUp", "Setup"}
STRUCTURAL_TAGS.update(side + rating for side in ("White", "Black") for rating in RATING_TAGS)

def eco_code(value):
    if not value or value == "?":
        return 0
    assert 3 <= len(value) <= 5 and value[0] in "ABCDE" and value[1:3].isdigit(), value
    base = (ord(value[0]) - ord("A")) * 100 + int(value[1:3])
    subdivision = 0
    if len(value) > 3:
        assert value[3] in "abcdefghijklmnopqrstuvwxyz", value
        subdivision = 1 + (ord(value[3]) - ord("a")) * 5
        if len(value) == 5:
            assert value[4] in "1234", value
            subdivision += int(value[4])
    return base * 131 + subdivision + 1

def extended_tags(tags, headers, m, record):
    # Physical tags remain raw in the fingerprint. Known textual tag names
    # may be compact-coded; structural metadata is verified separately.
    extra = {}
    for code, name, raw in tags:
        if name:
            assert code == len(name), (record, "tag length", code)
            key = name.decode("utf-8")
        else:
            assert 241 <= code <= 250, (record, "unqualified compact tag", code)
            key = COMMON_TAGS[code - 241]
        value = raw.decode("utf-8")
        if key not in STRUCTURAL_TAGS:
            assert key not in extra, (record, "duplicate tag", key)
            extra[key] = value
    expected = {key: value for key, value in headers.items() if key not in STRUCTURAL_TAGS}
    assert extra == expected, (record, "extra tags", extra, expected)
    assert m[10] == eco_code(headers.get("ECO")), (record, "ECO", m[10], headers.get("ECO"))
    for side, name in enumerate(("White", "Black")):
        present = [(code, int(headers[name + tag])) for code, tag in enumerate(RATING_TAGS)
                   if name + tag in headers and headers[name + tag].isdecimal()]
        assert len(present) <= 1, (record, "multiple rating types", name)
        if present:
            code, value = present[0]
            assert (m[5 + side], m[3 + side]) == (code, value), (record, "typed rating", name, present, m)
        else:
            assert m[3 + side] == 0, (record, "unexpected rating", name)
    return len(extra)

def main():
    p=argparse.ArgumentParser();p.add_argument("native",type=Path);p.add_argument("oracle",type=Path);p.add_argument("--output",type=Path,required=True);p.add_argument("--extended",action="store_true");p.add_argument("--known-502-authored-loss", action="store_true");p.add_argument("--owned",action="store_true");p.add_argument("--progress-every",type=int,default=0);a=p.parse_args()
    if a.known_502_authored_loss:
        assert a.extended
        assert hashlib.sha256(a.oracle.read_bytes()).hexdigest()=="2793e131abe2fbe59717d668b70bb9c2c45d80f1d1a5f70b3a0e5f01e5a7916f"
    producer_losses=[]
    counts={"records":0,"chess960":0,"moves":0,"mainline":0,"comments":0,"nags":0}
    if a.extended:counts["extra_tags"]=0
    h=hashlib.sha256()
    normalized_missing_names=0
    for i,(native,exp) in enumerate(itertools.zip_longest(from_native(a.native),expected(a.oracle))):
        assert native is not None and exp is not None
        got,m=native
        g,game=exp
        # GigaChess null Display is 0000 or --, normalize both only.
        got["moves"]=[(*x[:3],"0000") if x[0]=="M" and x[3] in ("--","0000") else x for x in got["moves"]]
        semantic_variant=got.pop("variant")
        raw_tags=got.pop("tags")
        if a.known_502_authored_loss and i == 0:
            # Precisely reproduce the historical writer's overlapping rating
            # bits. Never repair the decoded record, only classify input loss.
            assert g.headers["WhiteElo"]=="2400" and g.headers["BlackUSCF"]=="2300"
            assert m[3:7]==[2400,2300,1,0], (i,"unexpected historical raw rating tuple",m)
            producer_losses.append({"record":0,"input":{"WhiteElo":2400,"BlackUSCF":2300},
                                    "stored":{"WhiteRating":2400,"BlackElo":2300},
                                    "raw_rating_tuple":m[3:7]})
            del g.headers["WhiteElo"]
            del g.headers["BlackUSCF"]
            g.headers["WhiteRating"]="2400"
            g.headers["BlackElo"]="2300"
        if a.extended:counts["extra_tags"]+=extended_tags(raw_tags,g.headers,m,i)
        if a.owned:
            # ChessDB logical Missing deliberately collapses empty and
            # question-mark names. Physical comparisons remain byte exact.
            for k, raw in enumerate(game["names"]):
                if raw == "":
                    assert got["names"][k] == "?", (i,"missing name",k,got["names"][k])
                    game["names"][k] = "?"
                    normalized_missing_names += 1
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
        counts["mainline"]+=sum(x[0]=="M" and x[2]==0 for x in got["moves"])
        counts["comments"]+=len(got["comments"]);counts["nags"]+=len(got["nags"])
        h.update(json.dumps([got,m,semantic_variant,[(c,n.hex(),v.hex()) for c,n,v in raw_tags]],sort_keys=True).encode())
        if a.progress_every and counts["records"] % a.progress_every == 0:
            print(f"PGN oracle verified {counts['records']} records", file=sys.stderr, flush=True)
    result={"status":"physical-read-diagnostic-parity","counts":counts,"sha256":h.hexdigest()}
    if a.owned:
        result["owned_missing_name_normalizations"]=normalized_missing_names
    if a.known_502_authored_loss:
        assert len(producer_losses)==1 and counts["records"]==5
        result["status"]="reader-parity-with-exact-historical-producer-loss"
        result["producer_losses"]=producer_losses
    a.output.write_text(json.dumps(result,indent=2)+"\n");print(result)
if __name__=="__main__":main()
