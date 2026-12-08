"""Exact native SI5 benchmark source prefix, with no SI4 site normalization."""
import argparse
import hashlib
import json
import sys
from pathlib import Path


def main():
    p = argparse.ArgumentParser()
    p.add_argument("output", type=Path)
    p.add_argument("receipt", type=Path)
    p.add_argument("--count", type=int, required=True)
    a = p.parse_args()
    assert a.count > 0
    digest = hashlib.sha256()
    records = 0
    length = 0
    with a.output.open("wb") as output:
        for line in sys.stdin.buffer:
            if line.startswith(b'[Event "'):
                records += 1
            if records <= a.count:
                digest.update(line)
                output.write(line)
                length += len(line)
    assert records > a.count, (records, a.count)
    a.receipt.write_text(json.dumps({
        "records": a.count, "source_records": records, "bytes": length,
        "input_sha256": digest.hexdigest(), "projection": "none; exact PGN prefix",
    }, indent=2) + "\n")


if __name__ == "__main__":
    main()
