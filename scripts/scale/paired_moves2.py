"""Compare identical native moves2 diagnostics across exact A/A2/B builds."""
import argparse
import hashlib
import json
from pathlib import Path
import random
import statistics
import subprocess

p = argparse.ArgumentParser()
p.add_argument("--database", required=True)
p.add_argument("--baseline", required=True)
p.add_argument("--baseline-control", required=True)
p.add_argument("--candidate", required=True)
p.add_argument("--output", required=True)
p.add_argument("--pairs", type=int, required=True)
args = p.parse_args()
assert args.pairs >= 30
arms = {"A": args.baseline, "A2": args.baseline_control, "B": args.candidate}
rng = random.Random(20261214)
out = Path(args.output)
rows = []
expected = None
for block in range(args.pairs + 1):
    order = list(arms)
    rng.shuffle(order)
    for arm in order:
        result = subprocess.run(
            [arms[arm], args.database, "1"], check=True, capture_output=True, text=True
        )
        payload = json.loads(result.stdout)
        assert payload["workload"] == "start-board96-and-mainline-moves2"
        assert len(payload["samples"]) == 2
        assert {sample["borrowed"] for sample in payload["samples"]} == {False, True}
        for sample in payload["samples"]:
            identity = tuple(sample[k] for k in ("records", "plies", "digest"))
            if expected is None:
                expected = identity
            assert identity == expected, (block, arm, sample, expected)
            if block:
                rows.append(dict(sample, block=block, arm=arm, order=order.index(arm)))
        # Preserve partial raw evidence even when a later arm fails.
        out.write_text(json.dumps({"rows": rows, "complete": False}, indent=2) + "\n")
summary = {}
for mode in (False, True):
    by_arm = {arm: [r["ns"] for r in rows if r["arm"] == arm and r["borrowed"] == mode]
              for arm in arms}
    assert all(len(values) == args.pairs for values in by_arm.values())
    # Rows are emitted in block order, independently of the arm order.
    ratios = {}
    for arm in ("A2", "B"):
        values = [b / a for a, b in zip(by_arm["A"], by_arm[arm])]
        bootstrap = sorted(statistics.median(rng.choices(values, k=len(values))) for _ in range(10000))
        ratios[arm] = {"median": statistics.median(values),
                       "ci95": [bootstrap[250], bootstrap[9749]]}
    summary[str(mode)] = {
        "median_ns": {arm: statistics.median(v) for arm, v in by_arm.items()},
        "p95_ns": {arm: sorted(v)[(95 * len(v) + 99) // 100 - 1] for arm, v in by_arm.items()},
        "paired_ratio_vs_A": ratios,
    }
out.write_text(json.dumps({
    "rows": rows, "complete": True, "identity": expected, "summary": summary,
    "seed": 20261214, "blocks": args.pairs,
    "binary_sha256": {arm: hashlib.sha256(Path(path).read_bytes()).hexdigest()
                      for arm, path in arms.items()},
}, indent=2) + "\n")
