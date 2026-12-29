#!/usr/bin/env python3
"""Version-agnostic packaging and hosted qualification of ScidVault's exact release archive."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = "scripts/scid5/fixtures/geometry-48130628491/"
FOUNDATION_NAMES = ("gigachess", "chessdb", "chessdb-exec", "chessdb-conformance")


def load_release_meta():
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    version = manifest["package"]["version"]
    parts = version.split(".")
    assert len(parts) == 3 and all(p.isdigit() for p in parts), f"invalid semver: {version}"
    minor_doc = f"docs/performance-{parts[0]}.{parts[1]}.md"
    locked = json.loads((ROOT / "docs/provenance/locked-dependencies.json").read_text())
    foundation = {}
    for pkg in locked["packages"]:
        name = pkg["name"]
        if name in FOUNDATION_NAMES:
            foundation[name] = (
                pkg["version"],
                pkg.get("archive_source_revision", ""),
                pkg["checksum"],
            )
    assert set(foundation) == set(FOUNDATION_NAMES), f"missing foundation entries: {foundation}"
    return version, minor_doc, foundation


def run(*cmd, cwd=ROOT, env=None, capture=False):
    print("+", " ".join(map(str, cmd)), flush=True)
    return subprocess.run(
        list(map(str, cmd)),
        cwd=cwd,
        env=env,
        check=True,
        text=True,
        stdout=subprocess.PIPE if capture else None,
    ).stdout


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def dump(path: Path, obj):
    path.write_text(json.dumps(obj, indent=2) + "\n")


def lock_check(path: Path, version: str, foundation: dict, required=()):
    rows = tomllib.loads(path.read_text())["package"]
    for n in required:
        assert sum(x["name"] == n for x in rows) == 1, (path, n)
    for row in rows:
        n = row["name"]
        if n == "scidvault" and not row.get("source"):
            assert row["version"] == version, (path, row, version)
            continue
        if n in foundation:
            v, _, h = foundation[n]
            assert row["version"] == v and row["checksum"] == h, (path, row, foundation[n])
            assert row["source"] == "registry+https://github.com/rust-lang/crates.io-index", row
        assert not str(row.get("source", "")).startswith("git+"), row


def verify_archive(archive: Path, version: str, minor_doc: str, source: str, foundation: dict):
    prefix = f"scidvault-{version}/"
    allowed_prefix = ("src/", "tests/", "docs/provenance/", FIXTURE)
    allowed_exact = {
        ".cargo_vcs_info.json",
        "Cargo.toml",
        "Cargo.toml.orig",
        "Cargo.lock",
        "README.md",
        "CHANGELOG.md",
        "LICENSE",
        "THIRD_PARTY_NOTICES.md",
        "docs/provenance.md",
        "docs/user-guide.md",
        "docs/performance-0.2.md",
        minor_doc,
        "docs/benchmarks/upstream/plybyte/LICENSE",
        "docs/benchmarks/upstream/plybyte/README.md",
    }
    # A patch can carry its own narrowly named performance receipt. Admit
    # only the file matching this exact version, and only if Cargo.toml
    # explicitly packages it. Never broaden the archive to arbitrary docs.
    patch_doc = f"docs/performance-{version}.md"
    declared = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"].get("include", [])
    admits_patch_doc = f"/{patch_doc}" in declared
    if admits_patch_doc:
        allowed_exact.add(patch_doc)
    fixture_members = {
        FIXTURE + x
        for x in (
            "geometry.si5",
            "geometry.sn5",
            "geometry.sg5",
            "geometry-source.sha256",
            "README.md",
        )
    }
    members = {}
    with tarfile.open(archive) as tar:
        for m in tar.getmembers():
            if not m.isfile():
                continue
            assert m.name.startswith(prefix), m.name
            rel = m.name[len(prefix):]
            members[rel] = hashlib.sha256(tar.extractfile(m).read()).hexdigest()
        info = json.loads(tar.extractfile(prefix + ".cargo_vcs_info.json").read().decode())
        assert info["git"]["sha1"] == source and not info["git"].get("dirty"), info
        for fname in ("Cargo.toml.orig", "Cargo.toml"):
            parsed = tomllib.loads(tar.extractfile(prefix + fname).read().decode())
            assert "patch" not in parsed and "replace" not in parsed, fname
            assert parsed["package"]["version"] == version, parsed["package"]
        lock_bytes = tar.extractfile(prefix + "Cargo.lock").read()
    assert fixture_members <= set(members), sorted(members)
    assert all(x in allowed_exact or x.startswith(allowed_prefix) for x in members), sorted(members)
    assert {x for x in members if x.startswith(FIXTURE)} == fixture_members
    assert minor_doc in members, f"missing {minor_doc} in archive"
    if admits_patch_doc:
        assert patch_doc in members, f"missing {patch_doc} in archive"
    return members, lock_bytes


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument(
        "--mode",
        choices=[
            "package",
            "platform",
            "msrv",
            "fault",
            "conformance",
            "historical",
            "parser",
            "fuzz",
            "metadata",
            "explorer",
            "query",
        ],
        required=True,
    )
    p.add_argument("--archive", type=Path)
    p.add_argument("--tier", default="25000")
    p.add_argument("--samples", default="5")
    p.add_argument("--baseline-revision", default="689aedfc2c05d72fe569c0195e309b586d9c8fd4")
    a = p.parse_args()

    version, minor_doc, foundation = load_release_meta()
    out = a.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    source = run("git", "rev-parse", "HEAD", capture=True).strip()
    (out / "revision.txt").write_text(source + "\n")
    (out / "compiler.txt").write_text(run("rustc", "-vV", capture=True))

    for manifest in [ROOT / "Cargo.toml", *sorted(ROOT.glob("qualification/*/Cargo.toml"))]:
        m = tomllib.loads(manifest.read_text())
        assert "patch" not in m and "replace" not in m, manifest
        lock_check(manifest.with_name("Cargo.lock"), version, foundation)

    env = dict(os.environ, CARGO_INCREMENTAL="0", CARGO_BUILD_JOBS="2")

    with tempfile.TemporaryDirectory(prefix="scidvault-release-qual-") as d:
        temp = Path(d)
        if a.mode == "package":
            assert not run("git", "status", "--porcelain", capture=True).strip(), "dirty source"
            for manifest in [ROOT / "Cargo.toml", *sorted(ROOT.glob("qualification/*/Cargo.toml"))]:
                meta = run(
                    "cargo",
                    "metadata",
                    "--locked",
                    "--format-version",
                    "1",
                    "--manifest-path",
                    manifest,
                    env=env,
                    capture=True,
                )
                dump(out / (manifest.parent.name + "-metadata.json"), json.loads(meta))
            pkg_env = dict(env, CARGO_TARGET_DIR=str(temp / "target"))
            run("cargo", "package", "--locked", env=pkg_env)
            crate_name = f"scidvault-{version}.crate"
            archive = out / crate_name
            shutil.copy2(temp / "target" / "package" / crate_name, archive)
            sha = digest(archive)
            members, lock_bytes = verify_archive(archive, version, minor_doc, source, foundation)
            lock_path = out / "archive.lock"
            lock_path.write_bytes(lock_bytes)
            lock_check(lock_path, version, foundation, FOUNDATION_NAMES)
            dump(out / "member-sha256.json", members)
            dump(
                out / "receipt.json",
                {
                    "scidvault": {
                        "version": version,
                        "source": source,
                        "sha256": sha,
                        "bytes": archive.stat().st_size,
                    },
                    "foundation": foundation,
                    "registry_only": True,
                    "passed": True,
                },
            )
        elif a.mode in ("platform", "msrv"):
            assert a.archive, "--archive required"
            archive = a.archive.resolve()
            sha = digest(archive)
            receipt = json.loads((archive.parent / "receipt.json").read_text())["scidvault"]
            assert (
                receipt["version"],
                receipt["source"],
                receipt["sha256"],
                receipt["bytes"],
            ) == (version, source, sha, archive.stat().st_size), receipt
            verify_archive(archive, version, minor_doc, source, foundation)
            archive_root = temp / "unpacked"
            archive_root.mkdir()
            with tarfile.open(archive) as tar:
                tar.extractall(archive_root, filter="data")
            crate = archive_root / f"scidvault-{version}"
            lock_check(crate / "Cargo.lock", version, foundation, FOUNDATION_NAMES)
            run("cargo", "test", "--locked", "--release", cwd=crate, env=env)
            if a.mode == "platform":
                run(
                    "cargo",
                    "clippy",
                    "--locked",
                    "--all-targets",
                    "--",
                    "-D",
                    "warnings",
                    cwd=crate,
                    env=env,
                )
            else:
                run(
                    "cargo",
                    "doc",
                    "--locked",
                    "--no-deps",
                    cwd=crate,
                    env=dict(env, RUSTDOCFLAGS="-D warnings"),
                )
            consumer = temp / "consumer"
            (consumer / "src").mkdir(parents=True)
            chessdb_v = foundation["chessdb"][0]
            giga_v = foundation["gigachess"][0]
            (consumer / "Cargo.toml").write_text(
                f'[package]\nname="scidvault-external-consumer"\nversion="0.0.0"\nedition="2024"\nrust-version="1.88"\n'
                f'[dependencies]\nscidvault={{path={json.dumps(str(crate))}}}\n'
                f'chessdb={{version="={chessdb_v}",default-features=false}}\n'
                f'gigachess={{version="={giga_v}",default-features=false}}\n'
            )
            (consumer / "src/main.rs").write_text(
                """
use chessdb::{
    query::{ExactPosition, Expr, Query},
    read::{Database as _, OpeningCount, OpeningPreparationLimits, PreparedOpeningExplorer},
    record::Cancel,
};
fn main() {
    let path = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    let cancel = Cancel::default();
    let db = scidvault::Database::open(&path, scidvault::Options::default(), &cancel).unwrap();
    assert_eq!(db.family(), scidvault::Family::Si5);
    let query = Query::new(Expr::True);
    let board = gigachess::Board::startpos();
    let target = ExactPosition::from_board(&board);
    let prepared = db
        .read(&cancel, |s| s.prepare_opening(&query, &target, OpeningPreparationLimits::default()))
        .unwrap();
    db.read(&cancel, |s| {
        assert_eq!(s.opening_count(&query, &target)?, s.prepared_opening_count(&prepared)?);
        Ok(())
    })
    .unwrap();
    println!("SCIDVAULT_EXTERNAL_REGISTRY_CONSUMER_OK");
}
"""
            )
            run("cargo", "run", "--release", "--", crate / FIXTURE / "geometry.si5", cwd=consumer, env=env)
            lock_check(
                consumer / "Cargo.lock",
                version,
                foundation,
                ("scidvault", "chessdb", "chessdb-exec", "gigachess"),
            )
            shutil.copy2(consumer / "Cargo.lock", out / "consumer.lock")
            (out / "consumer-tree.txt").write_text(
                run("cargo", "tree", "--locked", cwd=consumer, env=env, capture=True)
            )
            dump(
                out / "receipt.json",
                {
                    "version": version,
                    "source": source,
                    "archive_sha256": sha,
                    "external_consumer": True,
                    "archive_tests": True,
                },
            )
        elif a.mode == "fault":
            run("bash", "scripts/faults/hosted.sh", env=env)
        elif a.mode == "conformance":
            run("bash", "scripts/conformance/hosted.sh", env=env)
        elif a.mode == "historical":
            run("bash", "scripts/legacy/hosted.sh", env=env)
        elif a.mode == "parser":
            run("cargo", "fmt", "--all", "--check", env=env)
            run("cargo", "clippy", "--locked", "--all-targets", "--", "-D", "warnings", env=env)
            run(
                "cargo",
                "test",
                "--release",
                "--locked",
                "codec::robustness::generated_parser_inputs_and_scratch_reuse",
                "--",
                "--exact",
                env=env,
            )
        elif a.mode == "metadata":
            manifest = ROOT / "qualification/metadata/Cargo.toml"
            run("cargo", "fmt", "--manifest-path", manifest, "--check", env=env)
            run(
                "cargo",
                "clippy",
                "--manifest-path",
                manifest,
                "--locked",
                "--all-targets",
                "--",
                "-D",
                "warnings",
                env=env,
            )
            run("cargo", "test", "--manifest-path", manifest, "--release", "--locked", env=env)
        elif a.mode == "fuzz":
            manifest = ROOT / "qualification/fuzz/Cargo.toml"
            lock = manifest.with_name("Cargo.lock")
            before = digest(lock)
            run(
                "cargo",
                "+nightly-2026-12-01",
                "metadata",
                "--locked",
                "--manifest-path",
                manifest,
                "--format-version",
                "1",
                env=env,
                capture=True,
            )
            run(
                "cargo",
                "+nightly-2026-12-01",
                "install",
                "cargo-fuzz",
                "--version",
                "0.13.2",
                "--locked",
                env=env,
            )
            run("python3", "qualification/fuzz/seed.py", "qualification/fuzz/corpus/native_parsers", env=env)
            with (out / "fuzz.txt").open("w") as log:
                subprocess.run(
                    [
                        "cargo",
                        "+nightly-2026-12-01",
                        "fuzz",
                        "run",
                        "--fuzz-dir",
                        "qualification/fuzz",
                        "native_parsers",
                        "--",
                        "-runs=200000",
                        "-max_total_time=180",
                        "-max_len=131072",
                        "-rss_limit_mb=2048",
                        "-timeout=5",
                        "-seed=20261208",
                    ],
                    cwd=ROOT,
                    env=env,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                    check=True,
                )
            assert before == digest(lock), "fuzz changed lockfile"
        elif a.mode in ("explorer", "query"):
            run_env = dict(env)
            if a.mode == "query":
                run_env["SCID5_BASELINE_REVISION"] = a.baseline_revision
            run(
                "bash",
                "scripts/scid5/baseline/hosted.sh",
                a.tier,
                "prepared-explorer" if a.mode == "explorer" else "query",
                a.samples,
                env=run_env,
            )
        if (ROOT / "evidence").is_dir():
            shutil.copytree(ROOT / "evidence", out / "native", dirs_exist_ok=True)
    print("RELEASE_QUALIFICATION_MODE_PASSED", version, a.mode, flush=True)


if __name__ == "__main__":
    main()
