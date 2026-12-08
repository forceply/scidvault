"""Small authored test for the independent writer comparison itself."""
import json
import tempfile
from pathlib import Path
from writer_compare import compare,semantic_rows

with tempfile.TemporaryDirectory() as t:
    t=Path(t)
    p=t/"source.pgn"
    p.write_text('[Event "Test"]\n[Site "?"]\n[Date "2026.12.08"]\n[Round "?"]\n[White "A"]\n[Black "B"]\n[Result "*"]\n\n1. e4 {main} (1. d4 $1 {branch}) e5 *\n',encoding="utf-8")
    ref=t/"reference.jsonl"
    ref.write_text("".join(json.dumps(row,ensure_ascii=False)+"\n" for row in semantic_rows(p)),encoding="utf-8")
    assert compare(ref,p)=={"records_compared":1,"mismatches":{},"equal":True}
    data=p.read_text()
    for old,new,field in [
        ("{branch}","{other}","comments"),
        ("$1","$2","nags"),
        ("2026.12.08","2026.12.07","headers"),
        ("1. d4","1. c4","moves"),
    ]:
        q=t/"altered.pgn";q.write_text(data.replace(old,new),encoding="utf-8")
        result=compare(ref,q)
        assert result["mismatches"]=={field:1},result
    q.write_text("",encoding="utf-8")
    assert compare(ref,q)["mismatches"]=={"record_count":1}
print("Writer oracle positive and negative controls passed")
