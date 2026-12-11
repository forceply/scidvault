"""Conservative x86-64 normalization: preserve immediates, registers, offsets,
instruction lengths and intra-function branch destinations. Relocated external
references resolve to named symbols + offsets where possible. Unresolved
references remain explicitly marked; no blanket semantic equivalence claim."""
import bisect, hashlib, json, pathlib, re, sys
root=pathlib.Path(sys.argv[1])
receipt=json.loads((root/"summary.json").read_text())
def normalize(arm, item):
    directory=root/arm
    symbols={}
    for line in (directory/"symbols.txt").read_text().splitlines():
        p=line.split(None,3)
        if len(p)==4:
            try: symbols.setdefault(int(p[0],16),[]).append((int(p[1],16),p[3]))
            except ValueError: pass
    starts=sorted(symbols)
    start=item["address"]; end=start+item["size_bytes"]
    def target(addr):
        if start<=addr<end: return f"LOCAL+{addr-start:#x}"
        i=bisect.bisect_right(starts,addr)-1
        if i>=0:
            base=starts[i]; hits=sorted(n for size,n in symbols[base] if addr-base<size or addr==base)
            if hits: return "|".join(hits)+f"+{addr-base:#x}"
        return f"UNRESOLVED@{addr:#x}"
    rows=[]; branches=[]; refs=[]; unresolved=0
    asm=(directory/item["disassembly"]).read_text()
    ins=[]
    for line in asm.splitlines():
        m=re.match(r"^\s*([0-9a-f]+):\s+([a-z][a-z0-9.]*)\s*(.*?)\s*$",line)
        if m: ins.append((int(m[1],16),m[2],m[3]))
    for i,(addr,op,args) in enumerate(ins):
        length=(ins[i+1][0] if i+1<len(ins) else end)-addr
        operands,_,comment=args.partition("#")
        # Keep raw instruction operands except relocation-dependent addresses.
        operands=" ".join(operands.split())
        direct=re.fullmatch(r"([0-9a-f]+)\s+<.*>",operands)
        if direct and (op.startswith("j") or op.startswith("call") or op.startswith("loop")):
            dest=target(int(direct[1],16)); branches.append([addr-start,op,dest]); operands=dest
        elif "%rip" in operands:
            m=re.match(r"\s*([0-9a-f]+)\s+<",comment)
            if m:
                dest=target(int(m[1],16));refs.append([addr-start,dest])
                operands=re.sub(r"-?0x[0-9a-f]+\(%rip\)",f"REF({dest})(%rip)",operands)
            else: unresolved+=1
        unresolved+=operands.count("UNRESOLVED@")
        rows.append([addr-start,length,op,operands])
    return {"instructions":rows,"branches":branches,"references":refs,"unresolved":unresolved,
            "sha256":hashlib.sha256(json.dumps(rows,separators=(",",":")).encode()).hexdigest(),
            "cross64":sum((start+off)%64+length>64 for off,length,_,_ in rows),
            "cross32":sum((start+off)%32+length>32 for off,length,_,_ in rows)}
result={}
for arm, data in receipt.items():
    result[arm]={item["symbol"]:normalize(arm,item) for item in data["selected"]}
(root/"normalized.json").write_text(json.dumps(result,indent=2)+"\n")
