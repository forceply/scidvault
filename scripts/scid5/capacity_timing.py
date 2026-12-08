"""Native timing after exact canonical native and sampled PGN qualification."""
import hashlib
import json
import statistics
import subprocess
import sys
from pathlib import Path

binary, database, receipt, output = map(Path, sys.argv[1:])
parity = json.loads(receipt.read_text())
assert parity["status"] == "exact-native-canonical-stream-parity"
counts = parity["records"]["native"]
report = {"status": "incomplete", "native_receipt": parity, "samples": [],
          "scope": "validated file-backed physical open/header/full annotated traversal; no PGN",
          "cache": "fresh processes; filesystem warm after parity"}
def save():
    output.write_text(json.dumps(report, indent=2) + "\n")
with binary.open("rb") as f:
    report["binary_sha256"] = hashlib.file_digest(f, "sha256").hexdigest()
rss = output.with_suffix(".rss")
for i in range(5):
    print(f"capacity timing sample {i+1}/5", flush=True)
    r = subprocess.run(["/usr/bin/time", "-f", "%M", "-o", str(rss), str(binary), str(database)], capture_output=True, text=True, timeout=600)
    assert r.returncode == 0, r.stderr
    sample = json.loads(r.stdout)
    sample["peak_rss_kib"] = int(rss.read_text().strip())
    for key in ("records", "moves", "nags"):
        assert sample[key] == counts[key], (key, sample[key], counts[key])
    assert sample["chess960"] == 0
    report["samples"].append(sample)
    save()
report["summary"] = {key: {"median": statistics.median(s[key] for s in report["samples"]),
                             "min": min(s[key] for s in report["samples"]),
                             "max": max(s[key] for s in report["samples"])}
                     for key in ("open_ns", "header_ns", "scan_ns", "peak_rss_kib")}
report["status"] = "native-capacity-timing-diagnostics"
save()
rss.unlink(missing_ok=True)
