"""Record native row, raw tag and start bytes, independently of Rust decoding."""
import json
import struct
import sys
from pathlib import Path


def main(path):
    index = path.read_bytes()
    assert len(index) % 56 == 0
    records = []
    with path.with_suffix(".sg5").open("rb") as bodies:
        for i, (a, b, c, site, rnd, d, ed, flags, high, low, mat, h, hp1, hp2) in enumerate(
            struct.iter_unpack("<14I", index)
        ):
            offset, length = ((high & 0x7fff) << 32) | low, high >> 15
            bodies.seek(offset)
            body = bodies.read(length)
            assert len(body) == length
            records.append({
                "id": i, "variant_bit": rnd >> 31, "offset": offset,
                "length": length, "row_hex": index[i*56:(i+1)*56].hex(),
                "body_hex": body.hex(),
            })
    print(json.dumps(records, indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]))
