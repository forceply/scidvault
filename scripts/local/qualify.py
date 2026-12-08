#!/usr/bin/env python3
"""Local-only receipt. Never upload anything; never disclose source paths or hashes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

p = argparse.ArgumentParser()
p.add_argument("index", type=Path)
p.add_argument("--encoding", required=True, choices=["utf8", "latin1", "windows1252"])
p.add_argument("--memory-mib", type=int, default=512)
p.add_argument("--receipt", type=Path, required=True, help="new private JSON file, outside checkout")
p.add_argument("--expected", type=Path, help="previous private receipt to compare stable counts and hashes")
a = p.parse_args()
root = Path(__file__).resolve().parents[2]
index = a.index.resolve(strict=True)
suffix = index.suffix.lower()
if suffix not in (".si3", ".si4", ".si5") or a.memory_mib <= 0:
    p.error("requires SI3/SI4/SI5 and positive memory limit")
receipt = a.receipt.resolve()
members = [index, index.with_suffix(".sn" + suffix[-1]), index.with_suffix(".sg" + suffix[-1])]
if receipt.is_relative_to(root) or receipt in members or receipt.exists():
    p.error("receipt must be a new file outside checkout and source members")
def fingerprint():
    result = {}
    for member in members:
        with member.open("rb") as f:
            result[member.suffix.lower()] = {"bytes": os.fstat(f.fileno()).st_size,
                                             "sha256": hashlib.file_digest(f, "sha256").hexdigest()}
    return result
before = fingerprint()
revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()
if subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=no"], cwd=root, text=True).strip():
    p.error("tracked checkout must be clean for a pinned receipt")
subprocess.run(["cargo", "build", "--release", "--locked", "--example", "private_qualification"], cwd=root, check=True)
target = Path(os.environ.get("CARGO_TARGET_DIR", str(root / "target")))
if not target.is_absolute():
    target = root / target
exe = target / "release/examples" / ("private_qualification.exe" if os.name == "nt" else "private_qualification")
# Capture private diagnostic text without printing it; even error details
# are not automatically included in the receipt.
run = subprocess.run([str(exe), str(index), a.encoding, str(a.memory_mib)], capture_output=True, text=True)
after = fingerprint()
if before != after:
    raise SystemExit("source changed; no receipt produced")
if run.returncode:
    raise SystemExit("qualification failed; no receipt produced (run diagnostic locally for details)")
counts = json.loads(run.stdout)
stable = {k:v for k,v in counts.items() if not k.endswith("_ns")}
if a.expected:
    expected = json.loads(a.expected.read_text())
    if expected["members"] != before or expected["encoding"] != a.encoding or expected["stable"] != stable:
        raise SystemExit("expected private receipt mismatch")
result = {"schema":1,"revision":revision,"encoding":a.encoding,"members":before,
          "stable":stable,"timings_ns":{k:v for k,v in counts.items() if k.endswith("_ns")},
          "unchanged":True,"scope":"physical and annotation inventory, not semantic oracle"}
# Exclusive creation, owner-only on POSIX. No automatic aggregate export.
fd = os.open(receipt, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
with os.fdopen(fd, "w") as f:
    json.dump(result, f, indent=2)
    f.write("\n")
print("Local qualification complete; private receipt created. Nothing uploaded.")
