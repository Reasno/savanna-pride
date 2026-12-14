#!/bin/sh
# Serve the three.js model viewer on the local machine.
set -eu
cd "$(dirname "$0")/.."
port="${1:-4175}"
printf 'Model preview: http://127.0.0.1:%s/web/preview/\n' "$port"
exec python3 -m http.server "$port" --bind 127.0.0.1
