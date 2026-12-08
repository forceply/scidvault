"""Timed diagnostics after independent per-record correctness qualification."""
import argparse
import hashlib
import json
import statistics
import subprocess
from pathlib import Path


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def main():
    p = argparse.ArgumentParser()
    p.add_argument("binary", type=Path)
    p.add_argument("database", type=Path)
    p.add_argument("parity", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--runs", type=int, default=5)
    a = p.parse_args()
    assert a.runs >= 5
    parity = json.loads(a.parity.read_text())
    assert parity["status"] == "physical-read-diagnostic-parity"
    report = {"status": "incomplete", "binary_sha256": sha(a.binary),
              "independent_receipt": parity,
              "scope": "file-backed validated physical records; validation then annotated traversal; no PGN/text export",
              "cache": "process fresh; OS cache uncontrolled after oracle gate", "samples": []}
    def save():
        a.output.write_text(json.dumps(report, indent=2) + "\n")
    rss = a.output.with_suffix(".rss.tmp")
    for run in range(a.runs):
        result = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss),
                                 str(a.binary), str(a.database)], capture_output=True, text=True)
        sample = {"run": run, "exit": result.returncode}
        report["samples"].append(sample)
        if result.returncode:
            sample["stderr"] = result.stderr[-2000:]
            save()
            raise RuntimeError("native read diagnostic failed")
        sample.update(json.loads(result.stdout))
        sample["peak_rss_kib"] = int(rss.read_text().strip())
        save()
        for key in ("records", "mainline", "moves", "nags", "chess960"):
            assert sample[key] == parity["counts"][key], (key, sample[key], parity["counts"][key])
    rss.unlink(missing_ok=True)
    report["summary"] = {}
    for field in ("open_ns", "header_ns", "scan_ns", "peak_rss_kib"):
        values = sorted(sample[field] for sample in report["samples"])
        report["summary"][field] = {"median": statistics.median(values), "min": values[0], "max": values[-1]}
    report["status"] = "independently-qualified-native-read-diagnostics"
    save()


if __name__ == "__main__":
    main()
