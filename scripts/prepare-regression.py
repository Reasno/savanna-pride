#!/usr/bin/env python3
"""Audit a published release and extract its exact browser build for regression."""
import hashlib
import json
from pathlib import Path
import sys
import subprocess
import zipfile

from pack import ASSET_FILE, stage_web, verify_release

tag, package_dir, web_dir = sys.argv[1:]
base = "https://gizlet.io/api/v1/gizlets/github.com/Reasno/savanna-pride"
release = json.loads(subprocess.check_output(
    ["curl", "--fail", "--silent", "--show-error", "--retry", "3",
     "--max-time", "60", f"{base}/releases/{tag}"], text=True
))
if release["status"] != "ready":
    raise SystemExit(f"{tag} is not ready on the Store")
package_dir, web_dir = Path(package_dir), Path(web_dir)
shared = verify_release(package_dir)
published = {p["file"]: p for p in release["packages"]}
packages = sorted(package_dir.glob("*.gzl"))
if set(published) != {p.name for p in packages}:
    raise SystemExit("Store packages do not match the GitHub release")
records = [{"file": ASSET_FILE, "size": shared["size"], "sha256": shared["sha256"]}]
for package in packages:
    with zipfile.ZipFile(package) as archive:
        manifest = json.loads(archive.read("manifest.json"))
        if manifest["version"] != tag.removeprefix("v"):
            raise SystemExit(f"Unexpected version in {package.name}")
        digest = hashlib.sha256(package.read_bytes()).hexdigest()
        store_package = published[package.name]
        if store_package["sha256"] != digest:
            raise SystemExit(f"Store checksum mismatch: {package.name}")
        assets = store_package.get("assets", [])
        if len(assets) != 1 or assets[0].get("file") != ASSET_FILE or any(
            assets[0].get(key) != value for key, value in shared.items()
        ):
            raise SystemExit(f"Store shared asset mismatch: {package.name}")
        records.append({"file": package.name, "sha256": digest, "files": len(archive.infolist())})
        if manifest["target"] == "wasm32-unknown-emscripten":
            web_dir.mkdir(parents=True, exist_ok=True)
            archive.extractall(web_dir)
stage_web(web_dir, package_dir / ASSET_FILE)
evidence = {"tag": tag, "store_status": release["status"], "packages": records}
(package_dir / "release-audit.json").write_text(json.dumps(evidence, indent=2) + "\n")
(package_dir / "SHA256SUMS.txt").write_text(
    "".join(f'{r["sha256"]}  {r["file"]}\n' for r in records)
)
print(json.dumps(evidence, indent=2))
