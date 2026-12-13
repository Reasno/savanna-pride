#!/usr/bin/env python3
"""Build deterministic archives and audit their contents before delivery."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import struct
import subprocess
import sys
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SPEC = tomllib.loads((ROOT / "gizlet.toml").read_text())
NOTICES = re.compile(r"^(LICENSE|LICENCE|NOTICE|COPYING|COPYRIGHT|OFL)(?:[.-].*)?$", re.I)
LOCAL = re.compile(rb"/(?:Users|root|(?:private/)?tmp|(?:private/)?var/folders)/[^\s/\0]+|/home/(?!web_user\b)[^\s/\0]+")
SECRET = re.compile(rb"-----BEGIN (?:[A-Z]+ )*PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9_]{20,}|gzk_[A-Za-z0-9_-]{16,}|https?://[^/\s:@]+:[^/\s@]+@")
WEB_FILES = {"index.html", "game.js", "savanna_pride.wasm", "player.js", "handheld.js", "handheld.css"}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def manifest(package):
    fields = ("id", "name", "names", "kind", "category", "platform", "version",
              "description", "descriptions", "color", "runtime")
    return {**{k: SPEC[k] for k in fields}, **package, "schema": 3, "icon": "icon.png"}

def licenses(metadata, sysroot, toolchain=None):
    files = {"licenses/" + f.name: f.read_bytes() for f in (ROOT / "assets").glob("*-OFL.txt")}
    files["licenses/ASSETS.md"] = (ROOT / "ASSETS.md").read_bytes()
    files["licenses/Savanna-Pride.txt"] = (ROOT / "LICENSE").read_bytes()
    for p in json.loads(metadata.read_text())["packages"]:
        if p["name"] == "savanna-pride":
            continue
        src = Path(p["manifest_path"]).parent
        candidates = list(src.iterdir()) + list((src / "licenses").glob("*"))
        valid = [f for f in candidates if f.is_file() and NOTICES.match(f.name)]
        if p["name"] == "raylib-sys":
            valid.append(src / "raylib/LICENSE")
        if not valid:
            raise ValueError(f"No license notice for {p['name']}")
        for f in valid:
            files[f"licenses/{p['name']}-{p['version']}/{f.relative_to(src).as_posix()}"] = f.read_bytes()
    rust = sysroot / "share/doc/rust"
    for f in sorted(rust.glob("COPYRIGHT*.html")) + sorted((rust / "licenses").glob("*.txt")):
        files[f"licenses/rust/{f.name}"] = f.read_bytes()
    if toolchain:
        for base, name in ((toolchain.parent, "zig"), (toolchain / "libunwind", "libunwind"),
                           (toolchain / "compiler_rt", "compiler-rt")):
            for f in base.glob("*"):
                if f.is_file() and NOTICES.match(f.name):
                    files[f"licenses/{name}/{f.name}"] = f.read_bytes()
    return files

def verify(path):
    with zipfile.ZipFile(path) as z:
        members = z.infolist()
        names = set(z.namelist())
        if len(names) != len(members) or z.testzip():
            raise ValueError("Duplicate entries or corrupt archive")
        raw = {name: z.read(name) for name in names}
        spec = json.loads(raw["manifest.json"])
        package = next(p for p in SPEC["packages"] if p["target"] == spec["target"])
        web = package["target"].startswith("wasm32")
        entry = package["entry"]
        required = {"manifest.json", "CHECKSUMS", "icon.png", "licenses/ASSETS.md",
                    "licenses/Savanna-Pride.txt", "licenses/Barlow-OFL.txt", "licenses/Noto-OFL.txt"}
        required |= WEB_FILES if web else {entry}
        if not required <= names:
            raise ValueError(f"Missing files: {required - names}")
        for f in members:
            if not stat.S_ISREG(f.external_attr >> 16) or any(p in ("", ".", "..") for p in f.filename.split("/")):
                raise ValueError(f"Unsafe archive member: {f.filename}")
            if f.filename not in required and not re.fullmatch(r"licenses/[A-Za-z0-9_.+/-]+", f.filename):
                raise ValueError(f"Unexpected archive member: {f.filename}")
        sums = "".join(f"{sha(raw[n])}  {n}\n" for n in sorted(names - {"CHECKSUMS"}))
        if sums.encode() != raw["CHECKSUMS"] or spec != manifest(package):
            raise ValueError("Manifest or checksum mismatch")
        if web:
            if raw["savanna_pride.wasm"][:8] != b"\0asm\x01\0\0\0":
                raise ValueError("Invalid WebAssembly header")
            if b"/sdk/input/1.js" not in raw["index.html"]:
                raise ValueError("Missing Gizlet input SDK")
        else:
            elf = raw[entry]
            if elf[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<HH", elf, 16) not in [(2, 183), (3, 183)]:
                raise ValueError("Entry must be a Linux ARM64 ELF")
            if not (z.getinfo(entry).external_attr >> 16) & 0o111 or b"libraylib.so.600\0" not in elf:
                raise ValueError("Invalid executable mode or runtime ABI")
        for name, data in raw.items():
            match = SECRET.search(data) or (None if name.startswith("licenses/") else LOCAL.search(data))
            if match:
                raise ValueError(f"Host path or credential pattern in {name}: {match[0][:100]!r}")
        return len(names)

def pack(package, files):
    files["icon.png"] = (ROOT / SPEC["icon"]).read_bytes()
    files["manifest.json"] = (json.dumps(manifest(package), ensure_ascii=False, indent=2) + "\n").encode()
    files["CHECKSUMS"] = "".join(f"{sha(files[n])}  {n}\n" for n in sorted(files)).encode()
    output = Path(os.environ.get("SAVANNA_PACKAGE_OUTPUT", ROOT / "dist"))
    dest = output / f'{SPEC["id"]}-{SPEC["version"]}-{package["target"]}-{package["tier"]}.gzl'
    with tempfile.TemporaryDirectory(prefix="savanna-package-") as tmp:
        candidate = Path(tmp) / dest.name
        with zipfile.ZipFile(candidate, "w") as z:
            for name, data in sorted(files.items()):
                member = zipfile.ZipInfo(name)
                member.create_system = 3
                member.external_attr = (0o100755 if name.startswith("bin/") else 0o100644) << 16
                z.writestr(member, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
        count = verify(candidate)
        dest.parent.mkdir(exist_ok=True)
        pending = dest.with_suffix(".pending")
        shutil.copyfile(candidate, pending)
        pending.replace(dest)
    print(f"{dest}\n{count} files audited; SHA-256 {sha(dest.read_bytes())}")

if __name__ == "__main__":
    mode = sys.argv[1]
    if mode == "verify":
        print(f"Verified {verify(Path(sys.argv[2]))} files.")
    elif mode == "native":
        binary, metadata, sysroot, ziglib = map(Path, sys.argv[2:])
        package = SPEC["packages"][0]
        files = licenses(metadata, sysroot, ziglib)
        files[package["entry"]] = binary.read_bytes()
        pack(package, files)
    elif mode == "web":
        import os
        cache = Path(os.environ.get("GIZLET_BUILD_CACHE", "/tmp/savanna-pride-build"))
        sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
        files = licenses(cache / "metadata-web.json", sysroot)
        emsdk = Path(os.environ.get("EMSDK", cache / "emsdk"))
        for f in (emsdk / "upstream/emscripten").glob("LICENSE*"):
            if f.is_file():
                files["licenses/emscripten/" + f.name] = f.read_bytes()
        for n, data in files.items():
            dest = ROOT / "dist/web" / n
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        files.update({n: (ROOT / "dist/web" / n).read_bytes() for n in WEB_FILES})
        pack(SPEC["packages"][1], files)
    else:
        raise SystemExit("Usage: pack.py native ELF METADATA SYSROOT ZIGLIB | web | verify FILE")
