"""Independently produce exact SI5 corpus in bounded PGN chunks.

Consumes checksum-verified concatenated archives. No original Site
normalization, repeated games, production writer or proprietary input.
"""
import argparse
import hashlib
import json
import subprocess
import sys
from pathlib import Path


def main():
    p = argparse.ArgumentParser()
    p.add_argument("oracle", type=Path)
    p.add_argument("oracle_script", type=Path)
    p.add_argument("database", type=Path)
    p.add_argument("work", type=Path)
    p.add_argument("receipt", type=Path)
    p.add_argument("--count", type=int, required=True)
    p.add_argument("--batch", type=int, default=500_000)
    a = p.parse_args()
    assert a.count > 0 and 0 < a.batch <= 1_000_000
    part = a.work / "part.pgn"
    digest = hashlib.sha256()
    count = total_bytes = imported = 0
    batches = []
    out = None

    def flush():
        nonlocal out, imported
        if out is None:
            return
        out.close()
        out = None
        mode = "create" if imported == 0 else "append"
        result = subprocess.run([str(a.oracle), str(a.oracle_script), mode,
                                 str(part), str(a.database), "SCID5"],
                                check=True, capture_output=True, text=True)
        observed = int(result.stdout.strip().splitlines()[-1])
        assert observed == min(count, a.count), (observed, count)
        with part.open("rb") as stream:
            batch_sha = hashlib.file_digest(stream, "sha256").hexdigest()
        batches.append({"first": imported, "end": observed,
                        "bytes": part.stat().st_size, "sha256": batch_sha})
        imported = observed
        part.unlink()
        print(f"independent producer: {imported} records", file=sys.stderr, flush=True)

    try:
        for line in sys.stdin.buffer:
            if line.startswith(b'[Event "'):
                if count and count % a.batch == 0:
                    flush()
                count += 1
                if count % 1_000_000 == 0:
                    print(f"source stream consumed: {count} records; imported: {imported}", file=sys.stderr, flush=True)
            if 0 < count <= a.count:
                if out is None:
                    out = part.open("wb")
                out.write(line)
                digest.update(line)
                total_bytes += len(line)
            # Drain the checked archive streams even after the prefix so
            # pipe failures and archive integrity cannot be hidden.
        flush()
        assert count > a.count and imported == a.count, (count, imported, a.count)
        a.receipt.write_text(json.dumps({"records": imported, "archive_records": count,
            "input_bytes": total_bytes, "input_sha256": digest.hexdigest(),
            "projection": "none; exact consecutive archive prefix",
            "batches": batches}, indent=2) + "\n")
    finally:
        if out is not None:
            out.close()


if __name__ == "__main__":
    main()
