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
ASSET = SPEC["assets"][0]
ASSET_FILE = f'{SPEC["id"]}-assets-{ASSET["name"]}.gzla'
APP_PACKAGE_LIMIT = 100 * 1024 * 1024

def sha(data):
    return hashlib.sha256(data).hexdigest()

def asset_sources():
    root = ROOT / "assets"
    paths = [root / name for name in ("models/savanna.spm", "models/materials.png")]
    paths += [root / "audio" / f"score-{scene}.ogg" for scene in ("wild", "camp", "battle", "victory")]
    paths += list((root / "screenplay").glob("*.png"))
    return dict(sorted((path.relative_to(root).as_posix(), path) for path in paths))

def asset_index():
    return (json.dumps(list(asset_sources()), indent=2) + "\n").encode()

def asset_manifest():
    return {"schema": 1, "id": SPEC["id"], **ASSET}

def asset_reference(path):
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {**ASSET, "size": path.stat().st_size, "sha256": digest}

def asset_path():
    output = Path(os.environ.get("SAVANNA_PACKAGE_OUTPUT", ROOT / "dist"))
    return Path(os.environ.get("SAVANNA_ASSET_PACK", output / ASSET_FILE))

def checksums(files):
    return "".join(f"{sha(data)}  {name}\n" for name, data in sorted(files.items())).encode()

def read_archive(path):
    with zipfile.ZipFile(path) as archive:
        members = archive.infolist()
        if len({f.filename for f in members}) != len(members):
            raise ValueError(f"Duplicate archive entries in {path.name}")
        for f in members:
            if not stat.S_ISREG(f.external_attr >> 16) or any(
                p in ("", ".", "..") or "\\" in p for p in f.filename.split("/")
            ):
                raise ValueError(f"Unsafe archive member: {f.filename}")
        return members, {f.filename: archive.read(f) for f in members}

def scan(files):
    for name, data in files.items():
        if SECRET.search(data) or (not name.startswith("licenses/") and LOCAL.search(data)):
            raise ValueError(f"Host path or credential pattern in {name}")

def verify_assets(path):
    _, files = read_archive(path)
    if files.pop("CHECKSUMS") != checksums(files):
        raise ValueError("Shared asset checksums do not match")
    scan(files)
    if json.loads(files.pop("asset.json")) != asset_manifest():
        raise ValueError("Shared asset manifest does not match gizlet.toml")
    sources = asset_sources()
    if files.pop("files.json") != asset_index() or files.keys() != sources.keys():
        raise ValueError("Unexpected shared asset file list")
    for name, source in sources.items():
        if files[name] != source.read_bytes():
            raise ValueError(f"Shared asset does not match source: {name}")
    return asset_reference(path)

def stage_web(destination, shared=None):
    if shared is None:
        files = {name: path.read_bytes() for name, path in asset_sources().items()}
        files["files.json"] = asset_index()
    else:
        verify_assets(shared)
        _, files = read_archive(shared)
        for name in ("asset.json", "CHECKSUMS"):
            del files[name]
    for name, data in files.items():
        path = destination / ASSET["mount"] / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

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

def manifest(package, shared, version=None):
    version = version or os.environ.get("SAVANNA_PACKAGE_VERSION", SPEC["version"])
    if version != SPEC["version"] and not re.fullmatch(re.escape(SPEC["version"]) + r"-dev\.[0-9]+", version):
        raise ValueError("Package version must match gizlet.toml or its numbered development version")
    fields = ("id", "name", "names", "kind", "category", "platform", "version",
              "description", "descriptions", "color", "runtime")
    if package["assets"] != [shared["name"]]:
        raise ValueError("Package does not declare the shared game assets")
    return {**{k: SPEC[k] for k in fields}, **package, "version": version, "schema": 4,
            "assets": [shared], "icon": "icon.png"}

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

def verify(path, shared=None):
    if shared is None:
        shared = verify_assets(path.with_name(ASSET_FILE))
    members, raw = read_archive(path)
    by_name = {f.filename: f for f in members}
    spec = json.loads(raw["manifest.json"])
    package = next(p for p in SPEC["packages"] if p["target"] == spec["target"])
    web = package["target"].startswith("wasm32")
    entry = package["entry"]
    required = {"manifest.json", "CHECKSUMS", "icon.png", "licenses/ASSETS.md",
                "licenses/Savanna-Pride.txt", "licenses/Barlow-OFL.txt", "licenses/Noto-OFL.txt",
                "licenses/Grab3D-Lion-CC0.txt"}
    required |= WEB_FILES if web else {entry}
    if not required <= raw.keys():
        raise ValueError(f"Missing files: {required - raw.keys()}")
    for name in raw.keys() - required:
        if not re.fullmatch(r"licenses/[A-Za-z0-9_.+/-]+", name):
            raise ValueError(f"Unexpected archive member: {name}")
    if raw.pop("CHECKSUMS") != checksums(raw) or spec != manifest(package, shared, spec["version"]):
        raise ValueError("Manifest or checksum mismatch")
    if web:
        wasm = raw["savanna_pride.wasm"]
        if wasm[:8] != b"\0asm\x01\0\0\0":
            raise ValueError("Invalid WebAssembly header")
        if b"/sdk/input/1.js" not in raw["index.html"]:
            raise ValueError("Missing Gizlet input SDK")
        executable = wasm_memory(wasm)
    else:
        executable = raw[entry]
        native_executable(executable, package["target"])
        if not (by_name[entry].external_attr >> 16) & 0o111:
            raise ValueError("Invalid executable mode")
    for asset in ("savanna-han.ttf", "barlow-condensed.ttf", "cover.png",
                  "title-cover.png", "terrain.png", "sky.png", "hud.png"):
        if (ROOT / "assets" / asset).read_bytes() not in executable:
            raise ValueError(f"Executable does not embed the current asset: {asset}")
    for name, source in asset_sources().items():
        if source.read_bytes() in executable:
            raise ValueError(f"Executable embeds a shared asset: {name}")
    for asset in sorted((ROOT / "assets/audio/narration").glob("*.ogg")):
        if asset.read_bytes() not in executable:
            raise ValueError(f"Executable does not embed the current narration clip: {asset.name}")
    scan(raw)
    return len(members)

def write_archive(dest, files, verify_archive):
    files["CHECKSUMS"] = checksums(files)
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="savanna-package-", dir=dest.parent) as tmp:
        candidate = Path(tmp) / dest.name
        with zipfile.ZipFile(candidate, "w") as z:
            for name, data in sorted(files.items()):
                member = zipfile.ZipInfo(name)
                member.create_system = 3
                member.external_attr = (0o100755 if name.startswith("bin/") else 0o100644) << 16
                z.writestr(member, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
        verify_archive(candidate)
        candidate.replace(dest)
    print(f"{dest}\n{len(files)} files audited; SHA-256 {sha(dest.read_bytes())}")

def pack_assets(dest):
    files = {name: source.read_bytes() for name, source in asset_sources().items()}
    files["asset.json"] = (json.dumps(asset_manifest(), indent=2) + "\n").encode()
    files["files.json"] = asset_index()
    write_archive(dest, files, verify_assets)

def pack(package, files):
    path = asset_path()
    if "SAVANNA_ASSET_PACK" not in os.environ:
        pack_assets(path)
    shared = verify_assets(path)
    spec = manifest(package, shared)
    files["icon.png"] = (ROOT / SPEC["icon"]).read_bytes()
    files["manifest.json"] = (json.dumps(spec, ensure_ascii=False, indent=2) + "\n").encode()
    output = Path(os.environ.get("SAVANNA_PACKAGE_OUTPUT", ROOT / "dist"))
    dest = output / f'{spec["id"]}-{spec["version"]}-{spec["target"]}-{spec["tier"]}.gzl'
    write_archive(dest, files, lambda path: verify(path, shared))

def verify_release(directory):
    shared = verify_assets(directory / ASSET_FILE)
    if set(directory.glob("*.gzla")) != {directory / ASSET_FILE}:
        raise ValueError("Release must contain exactly one shared asset pack")
    packages = sorted(directory.glob("*.gzl"))
    total = sum(p.stat().st_size for p in packages)
    if total > APP_PACKAGE_LIMIT:
        raise ValueError(f".gzl total: {total:,} bytes (Store limit: {APP_PACKAGE_LIMIT:,})")
    targets, versions = set(), set()
    for path in packages:
        verify(path, shared)
        with zipfile.ZipFile(path) as archive:
            spec = json.loads(archive.read("manifest.json"))
        if spec["target"] in targets or path.name != f'{spec["id"]}-{spec["version"]}-{spec["target"]}-{spec["tier"]}.gzl':
            raise ValueError(f"Duplicate target or invalid package name: {path.name}")
        targets.add(spec["target"])
        versions.add(spec["version"])
    if targets != {p["target"] for p in SPEC["packages"]} or len(versions) != 1:
        raise ValueError("Release does not cover each declared target at the same version")
    print(f"{len(packages)} app packages: {total:,} / {APP_PACKAGE_LIMIT:,} bytes; "
          f"shared assets: {shared['size']:,} bytes")
    return shared

if __name__ == "__main__":
    mode = sys.argv[1]
    if mode == "verify":
        print(f"Verified {verify(Path(sys.argv[2]))} files.")
    elif mode == "assets":
        pack_assets(asset_path())
    elif mode == "verify-release":
        verify_release(Path(sys.argv[2]))
    elif mode == "stage-web":
        stage_web(Path(sys.argv[2]), Path(sys.argv[3]) if len(sys.argv) > 3 else None)
    elif mode == "native":
        target, binary, metadata, sysroot = sys.argv[2:6]
        ziglib = Path(sys.argv[6]) if len(sys.argv) > 6 else None
        package = next(p for p in SPEC["packages"] if p["target"] == target)
        files = licenses(Path(metadata), Path(sysroot), ziglib)
        files[package["entry"]] = Path(binary).read_bytes()
        pack(package, files)
    elif mode == "web":
        cache = Path(os.environ.get("GIZLET_BUILD_CACHE", "/tmp/savanna-pride-build"))
        web_root = Path(os.environ.get("SAVANNA_WEB_ROOT", ROOT / "dist/web"))
        sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
        files = licenses(cache / "metadata-web.json", sysroot)
        emsdk = Path(os.environ.get("EMSDK", cache / "emsdk"))
        for f in (emsdk / "upstream/emscripten").glob("LICENSE*"):
            if f.is_file():
                files["licenses/emscripten/" + f.name] = f.read_bytes()
        for n, data in files.items():
            dest = web_root / n
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        files.update({n: (web_root / n).read_bytes() for n in WEB_FILES})
        web_package = next(p for p in SPEC["packages"] if p["target"] == "wasm32-unknown-emscripten")
        pack(web_package, files)
    else:
        raise SystemExit("Usage: pack.py native TARGET BINARY METADATA SYSROOT [ZIGLIB] | web | "
                         "assets | verify FILE | verify-release DIRECTORY | stage-web DIRECTORY [ASSET_PACK]")
