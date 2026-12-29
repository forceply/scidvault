"""Rebuild the two *synthetic* 25k SI5 corpora from the admitted 112-case geometry fixture.
Usage: python generate-local-corpus.py <fixture-directory> <output-directory> [mixed]
No unique real games or proprietary input. Repeated records have independently assigned legal SI5 offsets.
"""
import pathlib, struct, shutil, sys
source = pathlib.Path(sys.argv[1]); out = pathlib.Path(sys.argv[2]); mixed = len(sys.argv) > 3 and sys.argv[3] == "mixed"
out.mkdir(parents=True, exist_ok=True)
raw = (source / 'geometry.si5').read_bytes(); data = (source / 'geometry.sg5').read_bytes()
rows = [struct.unpack('<14I', raw[i:i+56]) for i in range(0, len(raw), 56)]
assert len(rows) == 112
index = bytearray(); games = bytearray()
for i in range(25000):
    if mixed and i % 8 < 3:
        body = bytes([0,0,15]) if i % 8 == 0 else bytes([0,0,0xcf,0xcf,15])
        n = len(body); w = [0] * 14; w[7] = (0 if i % 8 == 0 else 2) << 22
    else:
        w = list(rows[i % len(rows)]); offset = ((w[8]&0x7fff)<<32)|w[9]; n = w[8] >> 15
        body = data[offset:offset+n]; assert len(body) == n
    if len(games) // 131072 != (len(games)+n-1) // 131072:
        games.extend(b'\0' * (131072 - len(games)%131072))
    w[8] = (n<<15)|(len(games)>>32); w[9] = len(games)&0xffffffff
    index.extend(struct.pack('<14I', *w)); games.extend(body)
(out/'dataset.si5').write_bytes(index); (out/'dataset.sg5').write_bytes(games)
shutil.copy(source/'geometry.sn5', out/'dataset.sn5')
