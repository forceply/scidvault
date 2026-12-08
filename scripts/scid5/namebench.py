"""Same-runner A/A2/B physical namebase diagnostics. Not a release gate."""
import hashlib
import json
import random
import statistics
import subprocess
import sys
from pathlib import Path

from metadata_case import encode_entry


def fingerprint(groups):
    state = 14695981039346656037
    for kind, values in enumerate(groups):
        for raw in values:
            for byte in bytes([kind]) + len(raw).to_bytes(8, "little") + raw:
                state = ((state ^ byte) * 1099511628211) & ((1 << 64) - 1)
    return f"{state:016x}"


def main(work, output, binaries):
    rng = random.Random(61208)
    report = {"status": "incomplete", "scope": "valid namebase parse only",
              "binaries": {key: hashlib.sha256(path.read_bytes()).hexdigest()
                           for key, path in binaries.items()}, "cases": []}
    def save():
        output.write_text(json.dumps(report, indent=2) + "\n")
    for count in (100_000, 1_000_000):
        path = work / f"{count}.sn5"
        groups = [[] for _ in range(5)]
        with path.open("wb") as stream:
            for i in range(count):
                kind = 4 if i % 997 == 0 else rng.randrange(4)
                raw = (f"flag1{i % 13}" if kind == 4 else
                       f"name-{i % 10007:05d}-é棋-" + "x" * (i % 31)).encode()
                groups[kind].append(raw)
                stream.write(encode_entry(kind, raw))
        expected = fingerprint(groups)
        del groups
        item = {"entries": count, "bytes": path.stat().st_size,
                "source_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                "fingerprint": expected, "rounds": [], "summary": {}}
        report["cases"].append(item)
        for pair in range(5):
            order = list(binaries)
            rng.shuffle(order)
            for arm in order:
                rss = work / "rss.txt"
                run = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss),
                                      str(binaries[arm]), str(path), str(count), "30"],
                                     capture_output=True, text=True)
                row = {"pair": pair, "arm": arm, "exit": run.returncode}
                item["rounds"].append(row)
                if run.returncode:
                    row["stderr"] = run.stderr
                    save()
                    raise RuntimeError("benchmark process failed")
                row.update(json.loads(run.stdout))
                row["peak_rss_kib"] = int(rss.read_text().strip())
                save()
                assert row["fingerprint"] == expected
                assert len(row["samples_ns"]) == 30
        for arm in binaries:
            rows = [row for row in item["rounds"] if row["arm"] == arm]
            values = sorted(value for row in rows for value in row["samples_ns"])
            item["summary"][arm] = {
                "median_ns": statistics.median(values),
                "p95_ns": values[(95 * len(values) + 99)//100 - 1],
                "p99_ns": values[(99 * len(values) + 99)//100 - 1],
                "peak_rss_kib_median": statistics.median(row["peak_rss_kib"] for row in rows),
            }
        for arm in ("A2", "B"):
            ratios = []
            for pair in range(5):
                base = next(r for r in item["rounds"] if r["pair"] == pair and r["arm"] == "A")
                compare = next(r for r in item["rounds"] if r["pair"] == pair and r["arm"] == arm)
                ratios.append(statistics.median(compare["samples_ns"]) /
                              statistics.median(base["samples_ns"]))
            item["summary"][f"{arm}_over_A"] = {
                "ratios": ratios, "median": statistics.median(ratios)}
        assert hashlib.sha256(path.read_bytes()).hexdigest() == item["source_sha256"]
        save()
    report["status"] = "valid-namebase-parity-paired-diagnostics"
    save()
    print(json.dumps([case["summary"] for case in report["cases"]], indent=2))


if __name__ == "__main__":
    work, output, a, a2, b = map(Path, sys.argv[1:])
    main(work, output, {"A": a, "A2": a2, "B": b})
