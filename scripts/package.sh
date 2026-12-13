#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
project=$(pwd)
export PATH="$HOME/.cargo/bin:$PATH"
target=aarch64-unknown-linux-gnu
if [ "$#" -gt 1 ]; then
  for selected in "$@"; do "$0" "$selected"; done
  exit
fi
if [ "${1:-$target}" = "wasm32-unknown-emscripten" ]; then
  scripts/web.sh
  exec python3 scripts/pack.py web
fi
[ "${1:-$target}" = "$target" ] || { printf '%s\n' "Unsupported target: $1" >&2; exit 2; }
python=${PYTHON:-python3}
cache=${GIZLET_BUILD_CACHE:-/tmp/savanna-pride-build}
mkdir -p "$cache"

# Link to an official, SHA-256 pinned Runtime 1 image; the archive itself
# carries no runtime libraries.
if [ -z "${GIZLET_RAYLIB_LIB:-}" ]; then
  image_url=https://gizlet.io/assets/releases/v0.11.1/runtime/gizlet-runtime-1.sqfs
  image_sha=96551cfb32032c8f12aaf97313cbcc264c6c8e46a534a754a6335eb756fa0070
  image=${GIZLET_RUNTIME_IMAGE:-$cache/runtime-v0.11.1.sqfs}
  if [ ! -f "$image" ]; then
    curl -fL --retry 3 -C - "$image_url" -o "$image.part"
    mv "$image.part" "$image"
  fi
  digest=$("$python" -c 'import hashlib,sys; print(hashlib.file_digest(open(sys.argv[1],"rb"),"sha256").hexdigest())' "$image")
  [ "$digest" = "$image_sha" ] || { printf '%s\n' "Gizlet Runtime checksum mismatch: $image" >&2; exit 1; }
  GIZLET_RAYLIB_LIB=$cache/raylib-v0.11.1
  mkdir -p "$GIZLET_RAYLIB_LIB"
  unsquashfs -cat "$image" lib/libraylib.so.600 > "$GIZLET_RAYLIB_LIB/libraylib.so.tmp"
  mv "$GIZLET_RAYLIB_LIB/libraylib.so.tmp" "$GIZLET_RAYLIB_LIB/libraylib.so"
fi
export GIZLET_RAYLIB_LIB
[ -s "$GIZLET_RAYLIB_LIB/libraylib.so" ] || { printf '%s\n' 'GIZLET_RAYLIB_LIB must contain libraylib.so for arm64 Runtime 1.' >&2; exit 1; }

if [ -z "${ZIG:-}" ]; then
  if command -v zig >/dev/null 2>&1; then
    ZIG=$(command -v zig)
  else
    ZIG=$(uvx --from 'ziglang==0.15.2' python-zig env | "$python" scripts/zig-cc env zig_exe)
  fi
fi
export ZIG
ziglib=$("$ZIG" env | "$python" scripts/zig-cc env lib_dir)
export CARGO_TARGET_DIR="$cache/cargo-arm64"
export CC_aarch64_unknown_linux_gnu="$project/scripts/zig-cc"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$project/scripts/zig-cc"
export BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem \"$ziglib/libc/include/aarch64-linux-gnu\" -isystem \"$ziglib/libc/include/generic-glibc\" -isystem \"$ziglib/libc/include/any-linux-any\""
sysroot=$(rustc --print sysroot)
CARGO_ENCODED_RUSTFLAGS=$(printf '%s\037%s\037%s\037%s' \
  "--remap-path-prefix=$project=/src" "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" \
  "--remap-path-prefix=$sysroot=/rust" "--remap-path-prefix=$CARGO_TARGET_DIR=/build") \
  cargo build --release --locked --target "$target" --features gizlet-os
metadata=$(mktemp "$cache/meta.XXXXXX")
trap 'rm -f "$metadata"' EXIT HUP INT TERM
cargo metadata --locked --offline --filter-platform "$target" --format-version 1 --features gizlet-os > "$metadata"
"$python" scripts/pack.py native "$CARGO_TARGET_DIR/$target/release/savanna-pride" "$metadata" "$sysroot" "$ziglib"
