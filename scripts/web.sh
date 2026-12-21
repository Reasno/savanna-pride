#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
project=$(pwd)
export PATH="$HOME/.cargo/bin:$PATH"
cache=${GIZLET_BUILD_CACHE:-/tmp/savanna-pride-build}
if ! command -v emcc >/dev/null 2>&1; then
  source "${EMSDK:-$cache/emsdk}/emsdk_env.sh"
fi
export CARGO_TARGET_DIR="$cache/web"
export EMCC_CFLAGS="-O3 -sUSE_GLFW=3 -sGL_ENABLE_GET_PROC_ADDRESS=1 -ffile-prefix-map=$HOME/.cargo=/cargo -ffile-prefix-map=$cache=/build -ffile-prefix-map=/private$cache=/build"
export BINDGEN_EXTRA_CLANG_ARGS_wasm32_unknown_emscripten="--sysroot=$EMSDK/upstream/emscripten/cache/sysroot"
web_root=${SAVANNA_WEB_ROOT:-dist/web}
mkdir -p "$cache" "$web_root"
cargo metadata --locked --filter-platform wasm32-unknown-emscripten --format-version 1 > "$cache/metadata-web.json"
input=$(python3 -c 'import json,sys,pathlib; p=next(p for p in json.load(open(sys.argv[1]))["packages"] if p["name"]=="gizlet-device-input"); print(pathlib.Path(p["manifest_path"]).parent/"web/src/emscripten.js")' "$cache/metadata-web.json")
sysroot=$(rustc --print sysroot)
# The bundled bilingual narration needs additional static memory.
export CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_RUSTFLAGS="--remap-path-prefix=$project=/src --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$sysroot=/rust --remap-path-prefix=$cache=/build -C link-arg=-sUSE_GLFW=3 -C link-arg=-sALLOW_MEMORY_GROWTH=1 -C link-arg=-sINITIAL_MEMORY=100663296 -C link-arg=-sSTACK_SIZE=4194304 -C link-arg=-sFILESYSTEM=1 -C link-arg=-sASSERTIONS=1 -C link-arg=--js-library -C link-arg=$input -C link-arg=--js-library -C link-arg=$project/web/library.js -C link-arg=--pre-js -C link-arg=$project/web/assets.js"
cargo build --release --locked --target wasm32-unknown-emscripten
cp "$CARGO_TARGET_DIR/wasm32-unknown-emscripten/release/savanna-pride.js" "$web_root/game.js"
cp "$CARGO_TARGET_DIR/wasm32-unknown-emscripten/release/savanna_pride.wasm" "$web_root/savanna_pride.wasm"
cp web/index.html web/player.js web/handheld.js web/handheld.css "$web_root/"
python3 scripts/pack.py stage-web "$web_root"
printf '%s\n' "Browser game: $web_root/index.html"
