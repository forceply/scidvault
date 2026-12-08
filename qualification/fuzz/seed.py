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

# Synthetic SI5 seeds include official-producer geometries already retained
# with documented fixture rights. No proprietary database content.
fixture=Path(__file__).resolve().parents[2]/"scripts/scid5/fixtures/geometry-48130628491"
index=(fixture/"geometry.si5").read_bytes()
games=(fixture/"geometry.sg5").read_bytes()
for i in (0, 28, 34, 84, 90, 111):
    row=index[i*56:(i+1)*56]
    w4=int.from_bytes(row[16:20],"little")
    w8=int.from_bytes(row[32:36],"little")
    offset=((w8&32767)<<32)|int.from_bytes(row[36:40],"little")
    body=games[offset:offset+(w8>>15)]
    (out/f"si5-body-{i}").write_bytes(bytes([4+(w4>>31)])+body)
    (out/f"si5-row-{i}").write_bytes(bytes([6])+row)
(out/"si5-names").write_bytes(bytes([7])+(fixture/"geometry.sn5").read_bytes())
