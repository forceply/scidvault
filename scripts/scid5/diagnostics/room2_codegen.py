"""Capture first-party compiled code evidence; never inspect comparator binaries."""
import collections
import hashlib
import json
import pathlib
import re
import subprocess
import sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
arms = dict(zip(("A", "A2", "B", "P", "Q")[:len(sys.argv)-2], map(pathlib.Path, sys.argv[2:]), strict=True))
patterns = ("date_page", "DateSelection", "CompiledDateRange", "ordered_page", "query_count", "metadata_bench::main")
def call(*args):
    return subprocess.check_output(args, text=True)
summary = {}
for arm, binary in arms.items():
    directory = out / arm
    directory.mkdir()
    (directory / "sections.txt").write_text(call("readelf", "-W", "-S", str(binary)))
    (directory / "relocations.txt").write_text(call("readelf", "-W", "-r", str(binary)))
    symbols = call("nm", "-S", "-n", "-C", "--defined-only", str(binary))
    (directory / "symbols.txt").write_text(symbols)
    selected = []
    for line in symbols.splitlines():
        parts = line.split(None, 3)
        if len(parts) != 4 or parts[2] not in ("t", "T", "w", "W"):
            continue
        address, size = (int(x, 16) for x in parts[:2])
        name = parts[3]
        if size == 0 or not any(pattern in name for pattern in patterns):
            continue
        asm = call("objdump", "-d", "--no-show-raw-insn",
                   f"--start-address={address}", f"--stop-address={address+size}", str(binary))
        filename = f"{len(selected):04d}.asm"
        (directory / filename).write_text(asm)
        # Mnemonic inventory deliberately excludes addresses and operands.
        # Equal inventories do not imply equal instruction sequences/semantics.
        ins = re.findall(r"^\s*[0-9a-f]+:\s+([a-z][a-z0-9.]*)\b", asm, re.M)
        selected.append({"symbol": name, "address": address, "size_bytes": size,
                         "alignment": {str(n): address % n for n in (16, 32, 64, 4096)},
                         "mnemonics": dict(collections.Counter(ins)),
                         "mnemonic_sequence_sha256": hashlib.sha256("\n".join(ins).encode()).hexdigest(),
                         "disassembly": filename})
    assert selected, f"no selected first-party symbols: {arm}"
    with binary.open("rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    summary[arm] = {"binary_sha256": digest, "selected": selected}
(out / "summary.json").write_text(json.dumps(summary, indent=2)+"\n")
(out / "toolchain.txt").write_text(call("rustc", "-vV")+call("objdump", "--version")+call("nm", "--version"))
