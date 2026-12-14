#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${GIZLET_BUILD_CACHE:-/tmp/savanna-pride-build}/native}"
case "${1:-}" in
  run) shift; cargo run --release --locked -- "$@" ;;
  build) cargo build --release --locked ;;
  test) cargo fmt --all -- --check && cargo test --no-default-features --locked ;;
  test-model) cargo fmt --all -- --check && cargo test --locked --bin savanna-pride ;;
  package) shift; exec scripts/package.sh "$@" ;;
  web) exec scripts/web.sh ;;
  test-web) shift; exec node web/playtest.mjs "$@" ;;
  model-views) shift; exec node web/model-test.mjs "$@" ;;
  serve) exec node web/server.mjs "${2:-4173}" ;;
  *) printf '%s\n' 'Usage: scripts/dev.sh {run|build|test|test-model|package [TARGET...]|web|test-web|model-views|serve}' >&2; exit 2 ;;
esac
