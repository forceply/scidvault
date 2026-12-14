"""Randomized native-only stage diagnostics; no external equivalence claim."""
import argparse
import json
from pathlib import Path
import random
import statistics
import subprocess

p = argparse.ArgumentParser()
p.add_argument("binary")
p.add_argument("database")
p.add_argument("output")
p.add_argument("blocks", type=int)
a = p.parse_args()
assert a.blocks >= 30
rng = random.Random(20261214)
arms = {"read": "read", "checked": "checked", "direct": "direct",
        "direct2": "direct", "stage": "stage", "staged": "staged"}
rows = []
identities = {}
out = Path(a.output)
for block in range(a.blocks + 1):
    order = list(arms)
    rng.shuffle(order)
    for arm in order:
        mode = arms[arm]
        r = subprocess.run(["/usr/bin/time", "-f", "%M", a.binary, a.database, mode],
                           check=True, capture_output=True, text=True)
        d = json.loads(r.stdout)
        assert d["mode"] == mode
        d["peak_rss_kib"] = int(r.stderr.strip())
        for group, keys in [
            ("read", ("records", "bytes")),
            ("checked", ("records", "bytes", "all_plies", "mainline_plies", "branches", "move_digest")),
            ("query", ("membership_digest", "matches")),
        ]:
            if group == "checked" and mode == "read":
                continue
            if group == "query" and mode not in ("direct", "staged"):
                continue
            identity = [d[k] for k in keys]
            assert identities.setdefault(group, identity) == identity, (group, arm, d)
        if block:
            rows.append(dict(d, arm=arm, block=block, order=order.index(arm)))
        out.write_text(json.dumps({"complete": False, "rows": rows}, indent=2) + "\n")
summary = {}
for arm in arms:
    own = [r for r in rows if r["arm"] == arm]
    assert len(own) == a.blocks
    summary[arm] = {key: statistics.median(r[key] for r in own)
                    for key in ("open_ns", "scan_ns", "peak_rss_kib", "staged_capacity", "staged_growths")}
    values = sorted(r["scan_ns"] for r in own)
    summary[arm]["p95_scan_ns"] = values[(95*len(values)+99)//100-1]
for arm in ("direct2", "staged"):
    pairs = [next(r["scan_ns"] for r in rows if r["block"] == b and r["arm"] == arm) /
             next(r["scan_ns"] for r in rows if r["block"] == b and r["arm"] == "direct")
             for b in range(1, a.blocks+1)]
    bootstrap = sorted(statistics.median(rng.choices(pairs, k=len(pairs))) for _ in range(10000))
    summary[arm]["ratio_vs_direct"] = {"median": statistics.median(pairs),
                                      "ci95": [bootstrap[250], bootstrap[9749]]}
out.write_text(json.dumps({"complete": True, "rows": rows, "identities": identities,
                          "summary": summary, "blocks": a.blocks, "seed": 20261214}, indent=2) + "\n")
