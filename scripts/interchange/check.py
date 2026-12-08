#!/usr/bin/env python3
"""Cross-platform native interchange; no private or third-party corpus bytes."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

PLATFORMS = ("ubuntu-24.04", "ubuntu-24.04-arm", "windows-2025",
             "windows-11-arm", "macos-15", "macos-15-intel")

def sha(path):
    with path.open("rb") as f:
        h=hashlib.sha256()
        for block in iter(lambda:f.read(1<<20),b""):
            h.update(block)
        return h.hexdigest()

def exe(p):
    return p.with_suffix(".exe") if __import__("os").name == "nt" else p

def fingerprints(index):
    return {s: sha(index.with_suffix(s)) for s in
            (index.suffix, ".sn"+index.suffix[-1], ".sg"+index.suffix[-1])}

def diagnostics(index, driver):
    return {mode: hashlib.sha256(subprocess.check_output([driver, mode, index])).hexdigest()
            for mode in ("records", "opening")}

def write_receipt(path, payload):
    path.write_text(json.dumps(payload, indent=2, sort_keys=True)+"\n", encoding="utf-8")

def produce(args):
    args.output.mkdir(parents=True, exist_ok=False)
    writer=exe(Path("qualification/logical-writer/target/release/scidvault-logical-writer-qualification"))
    for name in ("authored", "generated"):
        subprocess.run([writer, args.inputs/f"{name}.jsonl", args.output/name], check=True)
    result={name: fingerprints(args.output/name/"database.si4") for name in ("authored", "generated")}
    write_receipt(args.output/"manifest.json", {"producer":args.platform,"physical":result})

def consume(args):
    driver=exe(Path("target/release/examples/driver_conformance"))
    output={}
    canonical={}
    for platform in PLATFORMS:
        root=args.inputs/f"native-{platform}"
        manifest=json.loads((root/"manifest.json").read_text())
        assert manifest["producer"]==platform
        output[platform]={}
        for name in ("authored","generated"):
            p=root/name/"database.si4"
            before=fingerprints(p)
            assert before==manifest["physical"][name]
            logical=diagnostics(p,driver)
            assert fingerprints(p)==before, (platform,name,"source changed")
            got={"physical":before,"logical":logical}
            if name in canonical:
                assert got==canonical[name], (args.platform,platform,name,"cross-producer mismatch")
            else:canonical[name]=got
            output[platform][name]=got
    historical=args.inputs/"native-historical"
    receipts=json.loads((historical/"manifest.json").read_text())
    for name,expected in receipts.items():
        p=historical/f"{name}.si3"
        assert fingerprints(p)==expected["physical"]
        got=diagnostics(p,driver)
        assert got==expected["logical"], (args.platform,name,"SCID3 semantic mismatch")
        assert fingerprints(p)==expected["physical"]
        output.setdefault("historical",{})[name]=expected
    args.output.mkdir(parents=True,exist_ok=True)
    write_receipt(args.output/"interchange.json",{"status":"exact-interchange-parity",
        "consumer":args.platform,"scid4_producers":len(PLATFORMS),"results":output})

def history(args):
    driver=exe(Path("target/release/examples/driver_conformance"))
    result={}
    for name in ("authored","generated"):
        p=args.inputs/f"{name}.si3"
        before=fingerprints(p)
        result[name]={"physical":before,"logical":diagnostics(p,driver)}
        assert fingerprints(p)==before
    write_receipt(args.inputs/"manifest.json",result)

def aggregate(args):
    baseline=None
    for platform in PLATFORMS:
        report=json.loads((args.inputs/f"interchange-{platform}"/"interchange.json").read_text())
        assert report["status"]=="exact-interchange-parity" and report["consumer"]==platform
        assert report["scid4_producers"]==len(PLATFORMS)
        if baseline is None:baseline=report["results"]
        else:assert report["results"]==baseline, (platform,"cross-reader parity")
    args.output.mkdir(parents=True,exist_ok=True)
    write_receipt(args.output/"aggregate.json",{"status":"exact-cross-producer-and-consumer-parity",
        "scid4_producer_consumer_pairs":len(PLATFORMS)**2,
        "scid4_database_checks":2*len(PLATFORMS)**2,
        "scid3_database_checks":2*len(PLATFORMS),"results":baseline})

def main():
    p=argparse.ArgumentParser()
    p.add_argument("mode",choices=["produce","consume","history","aggregate"])
    p.add_argument("--platform")
    p.add_argument("--inputs",type=Path,required=True)
    p.add_argument("--output",type=Path)
    a=p.parse_args()
    {"produce":produce,"consume":consume,"history":history,"aggregate":aggregate}[a.mode](a)

if __name__=="__main__":main()
