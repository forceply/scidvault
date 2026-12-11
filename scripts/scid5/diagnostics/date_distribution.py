"""Original synthetic SI5 headers, not a game-traversal corpus.
Known truth uses only the authored valid years and active/deleted status."""
import hashlib,json,pathlib,random,struct,sys
root=pathlib.Path(sys.argv[1]); n=int(sys.argv[2]); mode=sys.argv[3]
root.mkdir(parents=True,exist_ok=True)
path=root/"records.si5"
rng=random.Random(424242)
def packed(year, month=0,day=0):
    return year<<9|month<<5|day
def dates(i):
    if mode=="constant": return packed(2000,1,1),0
    if mode=="clustered":
        j=i//128
        return packed(1980+j%61,1+j%12,1+j%28), 0 if j%3 else packed(1990+j%40,1,1)
    if mode=="alternating":
        return (packed(2000,1,1),packed(2021,2,1)) if i%2==0 else (packed(2021,2,1),packed(2000,1,1))
    if mode=="diverse":
        def draw(j):
            if j%17==0:return 0
            y=rng.randrange(1980,2041)
            if j%7==0:return packed(y)
            m=rng.randrange(1,13)
            return packed(y,m,0 if j%5==0 else rng.randrange(1,29))
        return draw(i),draw(i+3)
    raise ValueError(mode)
counts=[0,0,0,0]; hits=[0,0]; prev=[None,None]
with path.open("wb") as f:
    for i in range(n):
        game,event=dates(i)
        flags=8 if i%37==36 else 0
        rating=2100 if i%3==0 else 0
        # Five name IDs, two packed dates/rating words, flags,
        # length=3/high offset=0, low offset=0, material, home/result/ECO,
        # eight home bytes. Same valid empty body shared by every row.
        f.write(struct.pack("<12I8s",0,0,0,0,0,game|(rating<<20),event,flags,3<<15,0,0,0,b"\0"*8))
        if not flags:
            counts[0]+=1;counts[1]+=int(1990<=game>>9<=2020);counts[2]+=int(1990<=event>>9<=2020);counts[3]+=int(rating==2100)
            for j,value in enumerate([game,event]):
                hits[j]+=int(prev[j]==value);prev[j]=value
path.with_suffix(".sg5").write_bytes(bytes([0,0,15]))
path.with_suffix(".sn5").write_bytes(b"\x08P\x09E\x0aS\x0bR")
receipt={"records":n,"distribution":mode,"expected_counts":counts,"active_adjacent_same_packed_dates":hits,
         "source_sha256":{p.suffix:hashlib.sha256(p.read_bytes()).hexdigest() for p in [path,path.with_suffix(".sg5"),path.with_suffix(".sn5")]},
         "scope":"authored header distribution only; shared empty body; not diverse chess games"}
(root/"expected.json").write_text(json.dumps(receipt,indent=2)+"\n")
