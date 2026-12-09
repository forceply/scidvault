#!/usr/bin/env python3
"""Independent native copy revisions; exact physical output and A/A/B control."""
import argparse
import hashlib
import json
import random
import shutil
import statistics
import subprocess
import tempfile
from pathlib import Path


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def members(path):
    return {ext: sha(path.with_suffix(ext)) for ext in (".si4", ".sn4", ".sg4")}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--source", type=Path, required=True)
    p.add_argument("--count", type=int, required=True)
    p.add_argument("--baseline", type=Path, required=True)
    p.add_argument("--baseline-control", type=Path)
    p.add_argument("--candidate", type=Path, required=True)
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--pairs", type=int, default=30)
    a = p.parse_args()
    assert a.pairs >= 30
    source = a.source.resolve()
    binaries = {"A": a.baseline.resolve(), "A2": (a.baseline_control or a.baseline).resolve(),
                "B": a.candidate.resolve()}
    before = members(source)
    expected = None
    report = {"status": "incomplete", "source": before,
              "records": a.count, "pairs": a.pairs,
              "binaries": {k: sha(v) for k, v in binaries.items()},
              "samples": [], "summary": {}}
    def save():
        a.output.write_text(json.dumps(report, indent=2) + "\n")
    rng = random.Random(20261208)
    with tempfile.TemporaryDirectory(prefix="native-copy-regression-") as directory:
        root = Path(directory)
        for pair in range(a.pairs):
            order = list(binaries)
            rng.shuffle(order)
            for mode in order:
                dest = root / f"{pair}-{mode}"
                rss = root / "rss"
                run = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss),
                                      str(binaries[mode]), str(source), str(dest)],
                                     capture_output=True, text=True)
                row = {"pair": pair, "mode": mode, "exit": run.returncode}
                if run.returncode:
                    row["diagnostic"] = run.stderr[-2000:]
                    report["samples"].append(row)
                    save()
                    raise RuntimeError("native copy failed")
                row.update(json.loads(run.stdout))
                row["peak_rss_kib"] = int(rss.read_text().strip())
                row["output"] = members(dest / "database.si4")
                report["samples"].append(row)
                save()
                sig = (row["records"], row["bytes"], row["source_evidence_records"],
                       row["reported_count_records"], row["output"])
                assert row["records"] == a.count
                assert row["source_evidence_records"] == a.count
                assert row["reported_count_records"] == 0
                if expected is None:
                    expected = sig
                assert sig == expected, "native output changed"
                shutil.rmtree(dest)
    for field in ("open_ns", "copy_ns", "peak_rss_kib"):
        rows = {m: [next(r[field] for r in report["samples"]
                         if r["pair"] == i and r["mode"] == m)
                    for i in range(a.pairs)] for m in binaries}
        report["summary"][field] = {
            "median": {m: statistics.median(v) for m, v in rows.items()},
            "p95": {m: sorted(v)[(95*len(v)+99)//100-1] for m, v in rows.items()},
            "AA_ratio": statistics.median(b/a for a,b in zip(rows["A"], rows["A2"])),
            "BA_ratio": statistics.median(b/a for a,b in zip(rows["A"], rows["B"])),
            "paired_ratios": [b/a for a,b in zip(rows["A"], rows["B"])]}
    assert members(source) == before
    report["source_unchanged"] = True
    report["status"] = "exact-native-output-parity-with-paired-evidence"
    save()


if __name__ == "__main__":
    main()
