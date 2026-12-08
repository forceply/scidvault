"""Scoped paired raw-field diagnostics, identical inputs and result sink."""
import argparse
import hashlib
import json
import random
import statistics
import subprocess
from pathlib import Path


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def main():
    p = argparse.ArgumentParser()
    p.add_argument("rust", type=Path)
    p.add_argument("module", type=Path)
    p.add_argument("js", type=Path)
    p.add_argument("work", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("fixture", type=Path)
    a = p.parse_args()
    commands = {"A": [str(a.rust)], "A2": [str(a.rust)],
                "scid-ts": ["node", "--max-old-space-size=4096", str(a.js), str(a.module)]}
    rng = random.Random(198960)
    report = {"scope": "all 32 raw SI5 scalar fields and identical arithmetic digest; no names, body reads, chess or logical validation",
              "cache": "fresh processes, warm OS cache after input verification",
              "status": "incomplete", "rust_sha256": sha(a.rust),
              "module_sha256": sha(a.module), "cases": []}

    def save():
        a.output.write_text(json.dumps(report, indent=2)+"\n")

    for count in [112, 100_000, 1_000_000]:
        if count == 112:
            path = a.fixture
            assert path.stat().st_size == count * 56
        else:
            path = a.work / "raw-bench.si5"
            # Intentionally arbitrary bit fields; not a game corpus. Generate
            # bounded chunks, do not construct large Python integers.
            with path.open("wb") as f:
                for start in range(0, count, 100_000):
                    f.write(rng.randbytes(56 * min(100_000,count-start)))
        before = sha(path)
        case = {"rows":count,"input_sha256":before,"samples":[]}
        report["cases"].append(case)
        expected = None
        for round_no in range(5):
            order = list(commands) * 6
            rng.shuffle(order)
            for arm in order:
                rss = a.work / "raw.rss"
                proc = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss),
                                       *commands[arm], str(path)], capture_output=True, text=True)
                sample = {"round":round_no,"arm":arm,"exit":proc.returncode}
                case["samples"].append(sample)
                if proc.returncode:
                    sample["stderr"]=proc.stderr[-4000:]
                    save()
                    raise RuntimeError("raw field benchmark failed")
                sample.update(json.loads(proc.stdout))
                sample["peak_rss_kib"]=int(rss.read_text().strip())
                stable = (sample["rows"],sample["fields"],sample["digest"])
                if expected is None:
                    expected=stable
                save()
                assert stable == expected and stable[:2] == (count,32), (arm,stable,expected)
        assert sha(path)==before
        case["digest"]=expected[2]
        case["summary"]={}
        for arm in commands:
            case["summary"][arm]={}
            for field in ("load_ns","scan_ns","peak_rss_kib"):
                v=sorted(x[field] for x in case["samples"] if x["arm"]==arm)
                assert len(v)==30
                case["summary"][arm][field]={"median":statistics.median(v),
                    "p95":v[28],"p99":v[29],"min":v[0],"max":v[-1]}
        case["paired_ratios"]={}
        for arm in ("A2","scid-ts"):
            ratios=[]
            for r in range(5):
                med=lambda k: statistics.median(x["scan_ns"] for x in case["samples"] if x["arm"]==k and x["round"]==r)
                ratios.append(med(arm)/med("A"))
            case["paired_ratios"][arm]={"samples":ratios,"median":statistics.median(ratios)}
        save()
        if count != 112:
            path.unlink()
    report["status"]="raw-scalar-digest-parity-paired-diagnostics"
    save()


if __name__ == "__main__":
    main()
