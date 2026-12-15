#!/usr/bin/env python3
"""Audit a published release and extract its exact browser build for regression."""
import hashlib
import json
from pathlib import Path
import sys
import subprocess
import zipfile

from pack import SPEC, verify

tag, package_dir, web_dir = sys.argv[1:]
base = "https://gizlet.io/api/v1/gizlets/github.com/Reasno/savanna-pride"
release = json.loads(subprocess.check_output(
    ["curl", "--fail", "--silent", "--show-error", "--retry", "3",
     "--max-time", "60", f"{base}/releases/{tag}"], text=True
))
if release["status"] != "ready":
    raise SystemExit(f"{tag} is not ready on the Store")
published = {p["file"]: p["sha256"] for p in release["packages"]}
packages = sorted(Path(package_dir).glob("*.gzl"))
targets = set()
records = []
for package in packages:
    with zipfile.ZipFile(package) as archive:
        manifest = json.loads(archive.read("manifest.json"))
        if manifest["version"] != tag.removeprefix("v"):
            raise SystemExit(f"Unexpected version in {package.name}")
        target = manifest["target"]
        if target in targets:
            raise SystemExit(f"Duplicate target: {target}")
        targets.add(target)
        count = verify(package)
        digest = hashlib.sha256(package.read_bytes()).hexdigest()
        if published.get(package.name) != digest:
            raise SystemExit(f"Store checksum mismatch: {package.name}")
        records.append({"file": package.name, "sha256": digest, "files": count})
        if target == "wasm32-unknown-emscripten":
            Path(web_dir).mkdir(parents=True, exist_ok=True)
            archive.extractall(web_dir)
if targets != {p["target"] for p in SPEC["packages"]}:
    raise SystemExit("Published packages do not cover all declared targets")
evidence = {"tag": tag, "store_status": release["status"], "packages": records}
(Path(package_dir) / "release-audit.json").write_text(json.dumps(evidence, indent=2) + "\n")
(Path(package_dir) / "SHA256SUMS.txt").write_text(
    "".join(f'{r["sha256"]}  {r["file"]}\n' for r in records)
)
print(json.dumps(evidence, indent=2))
