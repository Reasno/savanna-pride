#!/bin/sh
# scripts/package.sh [TARGET...]: builds Savanna Pride for each target and writes its .gzl
# and its shared .gzla to dist/. With no target it builds the Gizlet OS
# handheld package. SAVANNA_ASSET_PACK can point to an existing audited .gzla.
#
# Supported targets:
# - aarch64-unknown-linux-gnu: Gizlet OS; needs zig and the Runtime 1 libraylib.so.
# - x86_64-pc-windows-msvc: Windows x64; build on Windows with MSVC C++, CMake and LLVM.
# - aarch64-apple-darwin / x86_64-apple-darwin: macOS; build on macOS with CMake.
# - wasm32-unknown-emscripten: browser package, handled by scripts/web.sh.
set -eu
cd "$(dirname "$0")/.."
project=$(pwd)
export PATH="$HOME/.cargo/bin:$PATH"
python=${PYTHON:-python3}
cache=${GIZLET_BUILD_CACHE:-/tmp/savanna-pride-build}
if command -v cygpath >/dev/null 2>&1; then
  project=$(cygpath -m "$project")
  cache=$(cygpath -m "$cache")
fi
mkdir -p "$cache"

fail() {
  printf '%s\n' "$1" >&2
  exit 1
}

[ $# -gt 0 ] || set -- aarch64-unknown-linux-gnu
if [ "$#" -gt 1 ]; then
  for selected in "$@"; do "$0" "$selected"; done
  exit
fi
target=$1

case "$target" in
  wasm32-unknown-emscripten)
    scripts/web.sh
    exec "$python" scripts/pack.py web
    ;;
  aarch64-unknown-linux-gnu) ;;
  x86_64-pc-windows-msvc)
    case "$(uname -s)" in
      MINGW* | MSYS* | CYGWIN*) ;;
      *) fail "$target packages build only on Windows; CI builds them on windows-2025" ;;
    esac
    ;;
  aarch64-apple-darwin | x86_64-apple-darwin)
    [ "$(uname -s)" = Darwin ] || fail "$target packages build only on macOS; CI builds them on macOS runners"
    ;;
  *) fail "Unsupported target: $target" ;;
esac

sysroot=$(rustc --print sysroot)
if command -v cygpath >/dev/null 2>&1; then
  sysroot=$(cygpath -m "$sysroot")
fi
metadata=$(mktemp "$cache/meta.XXXXXX")
metadata_for_python=$metadata
if command -v cygpath >/dev/null 2>&1; then
  metadata_for_python=$(cygpath -m "$metadata")
fi
trap 'rm -f "$metadata"' EXIT HUP INT TERM

if [ "$target" = aarch64-unknown-linux-gnu ]; then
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
    [ "$digest" = "$image_sha" ] || fail "Gizlet Runtime checksum mismatch: $image"
    GIZLET_RAYLIB_LIB=$cache/raylib-v0.11.1
    mkdir -p "$GIZLET_RAYLIB_LIB"
    unsquashfs -cat "$image" lib/libraylib.so.600 > "$GIZLET_RAYLIB_LIB/libraylib.so.tmp"
    mv "$GIZLET_RAYLIB_LIB/libraylib.so.tmp" "$GIZLET_RAYLIB_LIB/libraylib.so"
  fi
  export GIZLET_RAYLIB_LIB
  [ -s "$GIZLET_RAYLIB_LIB/libraylib.so" ] || fail 'GIZLET_RAYLIB_LIB must contain libraylib.so for arm64 Runtime 1.'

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
  CARGO_ENCODED_RUSTFLAGS=$(printf '%s\037%s\037%s\037%s' \
    "--remap-path-prefix=$project=/src" "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo" \
    "--remap-path-prefix=$sysroot=/rust" "--remap-path-prefix=$CARGO_TARGET_DIR=/build") \
    cargo build --release --locked --target "$target" --features gizlet-os
  cargo metadata --locked --offline --filter-platform "$target" --format-version 1 --features gizlet-os > "$metadata"
  "$python" scripts/pack.py native "$target" "$CARGO_TARGET_DIR/$target/release/savanna-pride" "$metadata_for_python" "$sysroot" "$ziglib"
else
  exe=savanna-pride
  case "$target" in
    *-windows-*) exe=savanna-pride.exe ;;
  esac
  export CARGO_TARGET_DIR="$cache/cargo-$target"
  cargo_home=${CARGO_HOME:-$HOME/.cargo}
  if command -v cygpath >/dev/null 2>&1; then
    cargo_home=$(cygpath -m "$cargo_home")
  fi
  set -- \
    "--remap-path-prefix=$project=/src" \
    "--remap-path-prefix=$cargo_home=/cargo" \
    "--remap-path-prefix=$sysroot=/rust" \
    "--remap-path-prefix=$CARGO_TARGET_DIR=/build"
  if [ "$target" = x86_64-pc-windows-msvc ]; then
    set -- "$@" "-C" "target-feature=+crt-static"
  fi
  encoded_rustflags=$(printf '%s' "$1"; shift; for flag in "$@"; do printf '\037%s' "$flag"; done)
  CARGO_ENCODED_RUSTFLAGS="$encoded_rustflags" \
    cargo build --release --locked --target "$target"
  cargo metadata --locked --offline --filter-platform "$target" --format-version 1 > "$metadata"
  "$python" scripts/pack.py native "$target" "$CARGO_TARGET_DIR/$target/release/$exe" "$metadata_for_python" "$sysroot"
fi
