#!/usr/bin/env python3
"""Strict paired evidence gate, separate from output parity and measurement.

A positive median-ratio interval is an unresolved regression. Interval
overlap with 1 is inconclusive, not proof of equivalent performance.
"""
import argparse
import json
import random
import statistics
from pathlib import Path

def interval(ratios):
    assert len(ratios) >= 30
    rng = random.Random(96401)
    samples = sorted(statistics.median(rng.choices(ratios, k=len(ratios)))
                     for _ in range(5000))
    return [samples[125], samples[4875]]

def gate(directory):
    out = {"flags": [], "inconclusive": [], "cells": []}
    for label, count in (("plain", 25000), ("rich", 1000)):
        p = directory / f"{label}-paired.json"
        d = json.loads(p.read_text())
        assert d["status"] == "exact-native-output-parity-with-paired-evidence"
        assert d["source_unchanged"] and d["records"] == count
        pairs = d["pairs"]
        assert pairs >= 30
        for field in ("open_ns", "copy_ns", "peak_rss_kib"):
            rows = {k: {} for k in ("A", "A2", "B")}
            for sample in d["samples"]:
                key = sample["pair"]
                group = rows[sample["mode"]]
                assert sample["exit"] == 0 and key not in group
                assert sample[field] > 0
                group[key] = sample[field]
            assert all(set(group) == set(range(pairs)) for group in rows.values())
            aa = [rows["A2"][i] / rows["A"][i] for i in range(pairs)]
            ba = [rows["B"][i] / rows["A"][i] for i in range(pairs)]
            cell = {"corpus": label, "field": field,
                    "AA_median": statistics.median(aa), "AA_ci95": interval(aa),
                    "BA_median": statistics.median(ba), "BA_ci95": interval(ba)}
            out["cells"].append(cell)
            if cell["BA_ci95"][0] > 1:
                out["flags"].append([label, field])
            elif cell["BA_ci95"][1] > 1:
                out["inconclusive"].append([label, field])
    return out

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    report = gate(args.directory)
    (args.directory / "paired-writer-gate.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))
    if report["flags"]:
        raise SystemExit("Unresolved native writer performance flags")

if __name__ == "__main__":
    main()
