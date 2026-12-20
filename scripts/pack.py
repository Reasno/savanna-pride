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
SPEC = tomllib.loads((ROOT / "gizlet.toml").read_text(encoding="utf-8"))
NOTICES = re.compile(r"^(LICENSE|LICENCE|NOTICE|COPYING|COPYRIGHT|OFL)(?:[.-].*)?$", re.I)
LOCAL = re.compile(rb"/(?:Users|root|(?:private/)?tmp|(?:private/)?var/folders)/[^\s/\0]+|/home/(?!web_user\b)[^\s/\0]+")
SECRET = re.compile(rb"-----BEGIN (?:[A-Z]+ )*PRIVATE KEY-----|gh[pousr]_[A-Za-z0-9_]{20,}|gzk_[A-Za-z0-9_-]{16,}|https?://[^/\s:@]+:[^/\s@]+@")
WEB_FILES = {"index.html", "game.js", "savanna_pride.wasm", "player.js", "handheld.js", "handheld.css"}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def wasm_memory(data):
    """Reconstruct active data segments, including zero ranges omitted by wasm-opt."""
    def number(pos):
        value = 0
        for shift in range(0, 35, 7):
            if pos >= len(data):
                raise ValueError("Truncated WASM integer")
            byte = data[pos]
            pos += 1
            value |= (byte & 127) << shift
            if byte < 128:
                return value, pos
        raise ValueError("Invalid WASM integer")
    pos = 8
    while pos < len(data):
        section = data[pos]
        size, start = number(pos + 1)
        end = start + size
        if end > len(data):
            raise ValueError("Truncated WASM section")
        if section == 11:
            count, cursor = number(start)
            segments, limit = [], 0
            for _ in range(count):
                flag, cursor = number(cursor)
                if flag == 2:
                    memory, cursor = number(cursor)
                    if memory != 0:
                        raise ValueError("Expected the default WASM memory")
                elif flag != 0:
                    raise ValueError("Expected active WASM data segments")
                if data[cursor] != 0x41:
                    raise ValueError("Expected a constant WASM data offset")
                offset, cursor = number(cursor + 1)
                if data[cursor] != 0x0b:
                    raise ValueError("Invalid WASM data offset")
                length, cursor = number(cursor + 1)
                if cursor + length > end or offset + length > 256 * 1024 * 1024:
                    raise ValueError("WASM data exceeds audit bounds")
                segments.append((offset, cursor, length))
                limit = max(limit, offset + length)
                cursor += length
            if cursor != end:
                raise ValueError("Unexpected bytes after WASM data")
            memory = bytearray(limit)
            for offset, cursor, length in segments:
                memory[offset:offset+length] = data[cursor:cursor+length]
            return memory
        pos = end
    raise ValueError("Missing WASM asset data")

def manifest(package, version=None):
    version = version or os.environ.get("SAVANNA_PACKAGE_VERSION", SPEC["version"])
    if version != SPEC["version"] and not re.fullmatch(re.escape(SPEC["version"]) + r"-dev\.[0-9]+", version):
        raise ValueError("Package version must match gizlet.toml or its numbered development version")
    fields = ("id", "name", "names", "kind", "category", "platform", "version",
              "description", "descriptions", "color", "runtime")
    return {**{k: SPEC[k] for k in fields}, **package, "version": version, "schema": 3, "icon": "icon.png"}

def native_executable(data, target):
    if target == "aarch64-unknown-linux-gnu":
        if data[:6] != b"\x7fELF\x02\x01":
            raise ValueError("Entry must be a Linux ARM64 ELF")
        machine, osabi = struct.unpack_from("<HH", data, 16)
        if (machine, osabi) not in [(2, 183), (3, 183)]:
            raise ValueError("Entry must be a Linux ARM64 ELF")
        if b"libraylib.so.600\0" not in data:
            raise ValueError("Missing handheld Runtime 1 raylib ABI")
    elif target in {"aarch64-apple-darwin", "x86_64-apple-darwin"}:
        if data[:4] != b"\xcf\xfa\xed\xfe":
            raise ValueError("Entry must be a 64-bit macOS Mach-O executable")
        cpu_type, _ = struct.unpack_from("<Ii", data, 4)
        expected = {"aarch64-apple-darwin": 0x0100000c, "x86_64-apple-darwin": 0x01000007}
        if cpu_type != expected[target]:
            raise ValueError("Entry Mach-O CPU type does not match its package target")
        file_type = struct.unpack_from("<I", data, 12)[0]
        if file_type != 2:
            raise ValueError("Entry Mach-O is not an executable")
    elif target == "x86_64-pc-windows-msvc":
        if data[:2] != b"MZ":
            raise ValueError("Entry must be a Windows PE executable")
        pe_offset = struct.unpack_from("<I", data, 0x3c)[0]
        if data[pe_offset:pe_offset + 4] != b"PE\0\0":
            raise ValueError("Entry does not contain a PE header")
        machine = struct.unpack_from("<H", data, pe_offset + 4)[0]
        if machine != 0x8664:
            raise ValueError("Entry PE machine type does not match x86_64 Windows")
    else:
        raise ValueError(f"Unsupported native target: {target}")


def licenses(metadata, sysroot, toolchain=None):
    files = {"licenses/" + f.name: f.read_bytes() for f in (ROOT / "assets").glob("*-OFL.txt")}
    files["licenses/ASSETS.md"] = (ROOT / "ASSETS.md").read_bytes()
    files["licenses/Savanna-Pride.txt"] = (ROOT / "LICENSE").read_bytes()
    files["licenses/Grab3D-Lion-CC0.txt"] = (
        ROOT / "references/open-models/source/Grab3D-Lion-CC0.txt"
    ).read_bytes()
    for p in json.loads(metadata.read_text(encoding="utf-8"))["packages"]:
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
                    "licenses/Savanna-Pride.txt", "licenses/Barlow-OFL.txt", "licenses/Noto-OFL.txt",
                    "licenses/Grab3D-Lion-CC0.txt"}
        required |= WEB_FILES if web else {entry}
        if not required <= names:
            raise ValueError(f"Missing files: {required - names}")
        for f in members:
            if not stat.S_ISREG(f.external_attr >> 16) or any(p in ("", ".", "..") for p in f.filename.split("/")):
                raise ValueError(f"Unsafe archive member: {f.filename}")
            if f.filename not in required and not re.fullmatch(r"licenses/[A-Za-z0-9_.+/-]+", f.filename):
                raise ValueError(f"Unexpected archive member: {f.filename}")
        sums = "".join(f"{sha(raw[n])}  {n}\n" for n in sorted(names - {"CHECKSUMS"}))
        if sums.encode() != raw["CHECKSUMS"] or spec != manifest(package, spec["version"]):
            raise ValueError("Manifest or checksum mismatch")
        if web:
            if raw["savanna_pride.wasm"][:8] != b"\0asm\x01\0\0\0":
                raise ValueError("Invalid WebAssembly header")
            if b"/sdk/input/1.js" not in raw["index.html"]:
                raise ValueError("Missing Gizlet input SDK")
        else:
            executable = raw[entry]
            native_executable(executable, package["target"])
            if not (z.getinfo(entry).external_attr >> 16) & 0o111:
                raise ValueError("Invalid executable mode")
        executable = wasm_memory(raw["savanna_pride.wasm"]) if web else raw[entry]
        for asset in ("savanna-han.ttf", "barlow-condensed.ttf"):
            if (ROOT / "assets" / asset).read_bytes() not in executable:
                raise ValueError(f"Executable does not embed the current UI font: {asset}")
        for asset in ("cover.png", "title-cover.png", "terrain.png", "sky.png", "hud.png"):
            if (ROOT / "assets" / asset).read_bytes() not in executable:
                raise ValueError(f"Executable does not embed the current painting: {asset}")
        for asset in ("savanna.spm", "materials.png"):
            if (ROOT / "assets/models" / asset).read_bytes() not in executable:
                raise ValueError(f"Executable does not embed the current Blender asset: {asset}")
        for asset in sorted((ROOT / "assets/screenplay").glob("*.png")):
            if asset.read_bytes() not in executable:
                raise ValueError(f"Executable does not embed the runtime illustration: {asset.name}")
        for scene in ("wild", "camp", "battle", "victory"):
            asset = f"score-{scene}.ogg"
            if (ROOT / "assets/audio" / asset).read_bytes() not in executable:
                raise ValueError(f"Executable does not embed the current soundtrack: {asset}")
        for asset in sorted((ROOT / "assets/audio/narration").glob("*.ogg")):
            if asset.read_bytes() not in executable:
                raise ValueError(f"Executable does not embed the current narration clip: {asset.name}")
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
    dest = output / f'{SPEC["id"]}-{manifest(package)["version"]}-{package["target"]}-{package["tier"]}.gzl'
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
        target, binary, metadata, sysroot = sys.argv[2:6]
        ziglib = Path(sys.argv[6]) if len(sys.argv) > 6 else None
        package = next(p for p in SPEC["packages"] if p["target"] == target)
        files = licenses(Path(metadata), Path(sysroot), ziglib)
        files[package["entry"]] = Path(binary).read_bytes()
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
        web_package = next(p for p in SPEC["packages"] if p["target"] == "wasm32-unknown-emscripten")
        pack(web_package, files)
    else:
        raise SystemExit("Usage: pack.py native TARGET BINARY METADATA SYSROOT [ZIGLIB] | web | verify FILE")
