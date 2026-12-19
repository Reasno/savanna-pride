#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
blender="${BLENDER:-/Applications/Blender.app/Contents/MacOS/Blender}"
if [ ! -x "$blender" ]; then
  blender=$(command -v blender) || { printf '%s\n' 'Install Blender or set BLENDER to its executable.' >&2; exit 1; }
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/savanna-pride-build/native}"
cache="${GIZLET_BUILD_CACHE:-/tmp/savanna-pride-build}"
mkdir -p "$cache" assets/blender assets/models
case "${1:-export}" in
  giraffe|drinking|lion-motion|cliff-uv)
    "$blender" --background assets/blender/savanna.blend --python-exit-code 1 --python scripts/blender_models.py -- "$1" "$PWD"
    ;;
  camp|dens|water|watershed|spring-ground|range|golden)
    cargo run --quiet --locked --no-default-features --example blender_world > "$cache/blender-world.json"
    "$blender" --background assets/blender/savanna.blend --python-exit-code 1 --python scripts/blender_models.py -- "$1" "$PWD" "$cache/blender-world.json"
    ;;
  create)
    cargo run --quiet --locked --no-default-features --example blender_world > "$cache/blender-world.json"
    "$blender" --background --factory-startup --python-exit-code 1 --python scripts/blender_models.py -- create "$PWD" "$cache/blender-world.json"
    ;;
  export)
    "$blender" --background assets/blender/savanna.blend --python-exit-code 1 --python scripts/blender_models.py -- export "$PWD"
    ;;
  *) printf '%s\n' 'Usage: scripts/blender-models.sh {create|export|golden|camp|dens|water|watershed|spring-ground|range|giraffe|drinking|lion-motion|cliff-uv}' >&2; exit 2 ;;
esac
