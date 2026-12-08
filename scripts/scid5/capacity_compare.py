"""Compare complete canonical native streams with bounded buffering.

No FIFO open-order dependence, no giant PGN or TSV file. Both native
executables must finish successfully and all output bytes must match.
"""
import argparse
import hashlib
import json
import queue
import re
import subprocess
import threading
import time
from pathlib import Path

CHUNK = 1 << 20
STALL_SECONDS = 180


def main():
    p = argparse.ArgumentParser()
    p.add_argument("native", type=Path)
    p.add_argument("official", type=Path)
    p.add_argument("database", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--count", required=True, type=int)
    a = p.parse_args()
    report = {"status": "incomplete",
              "scope": "exact canonical native header, roster, start, extra tags and annotated tree; owned typed rating facts; standard chess",
              "expected_records": a.count, "matched_bytes": 0, "records": {}}
    def save():
        a.output.write_text(json.dumps(report, indent=2) + "\n")
    save()
    children = []
    logs = []
    queues = []
    digest = hashlib.sha256()
    def reader(stream, q):
        try:
            while True:
                b = stream.read(CHUNK)
                q.put(b)
                if not b:
                    break
        except Exception as ex:
            q.put(ex)
    try:
        for name, executable in (("native", a.native), ("official", a.official)):
            log = a.output.with_name(a.output.stem + "-" + name + ".log")
            logs.append(log)
            with log.open("wb") as err:
                child = subprocess.Popen([str(executable), str(a.database)], stdout=subprocess.PIPE, stderr=err)
            children.append(child)
            q = queue.Queue(maxsize=2)
            queues.append(q)
            threading.Thread(target=reader, args=(child.stdout, q), daemon=True).start()
        last = time.monotonic()
        while True:
            data = []
            for name, q in zip(("native", "official"), queues):
                try:
                    b = q.get(timeout=STALL_SECONDS)
                except queue.Empty:
                    raise RuntimeError(f"{name}: no new canonical bytes for {STALL_SECONDS}s") from None
                if isinstance(b, Exception):
                    raise b
                data.append(b)
            left, right = data
            if left != right:
                offset = next((i for i, (x, y) in enumerate(zip(left, right)) if x != y), min(len(left), len(right)))
                report["first_mismatch_offset"] = report["matched_bytes"] + offset
                report["native_context_hex"] = left[max(0, offset-16):offset+32].hex()
                report["official_context_hex"] = right[max(0, offset-16):offset+32].hex()
                raise AssertionError(f"native byte mismatch at {report['first_mismatch_offset']}")
            if not left:
                break
            digest.update(left)
            report["matched_bytes"] += len(left)
            if time.monotonic() - last >= 20:
                for name, log in zip(("native", "official"), logs):
                    lines = log.read_text(errors="replace").splitlines()
                    if lines:
                        print(f"{name}: {lines[-1]}", flush=True)
                print(f"capacity: {report['matched_bytes']:,} exact bytes compared", flush=True)
                save()
                last = time.monotonic()
        stats = []
        for name, child, log in zip(("native", "official"), children, logs):
            status = child.wait(timeout=30)
            text = log.read_text(errors="replace")
            assert status == 0, (name, status, text[-3000:])
            match = re.search(r"^complete records=(\d+) moves=(\d+) comments=(\d+) nags=(\d+) variations=(\d+)$", text, re.M)
            assert match, (name, text[-3000:])
            result = dict(zip(("records", "moves", "comments", "nags", "variations"), map(int, match.groups())))
            assert result["records"] == a.count, (name, result)
            report["records"][name] = result
            stats.append(result)
        assert stats[0] == stats[1], stats
        report["sha256"] = digest.hexdigest()
        report["status"] = "exact-native-canonical-stream-parity"
        print(json.dumps(report), flush=True)
    except BaseException as exc:
        report["error"] = repr(exc)
        raise
    finally:
        for child in children:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait(timeout=10)
        save()


if __name__ == "__main__":
    main()
