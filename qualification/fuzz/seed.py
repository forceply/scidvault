#!/usr/bin/env python3
from pathlib import Path
import sys
out=Path(sys.argv[1]);out.mkdir(parents=True,exist_ok=True)
bodies=[bytes([0,0,15]),bytes([0,0,207,15]),bytes([0,0,207,12,15,120,0]),bytes([0,0,207,13,191,14,15])]
for i,body in enumerate(bodies):
    for kind in [0,1]:
        (out/f"body-{kind}-{i}").write_bytes(bytes([kind])+body)
for version,header,width in [(300,128,46),(400,182,47)]:
    raw=bytearray(header+width);raw[:8]=b"Scid.si\0";raw[8:10]=version.to_bytes(2,"big");raw[16]=1
    (out/f"index-{version}").write_bytes(bytes([2])+raw)
raw=bytearray(36);raw[:8]=b"Scid.sn\0";raw[14]=2
raw.extend(bytes([0,0,1,3])+b"abc"+bytes([0,1,1,3,2])+b"d")
(out/"names").write_bytes(bytes([3])+raw)
