#!/usr/bin/env bash
# The whole product, as a person uses it, on this computer only: a home computer, a camera that films a
# made-up picture, and a browser. Needs Chrome, ffmpeg and node; nothing of a home that runs here is touched.
#   e2e/run.sh           builds what isn't built, then goes through home.mjs
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
ROOT="$(dirname "$PWD")"
export PATH="$HOME/.cargo/bin:$PATH"
[[ -d node_modules ]] || npm ci --silent
[[ -f $ROOT/web/dist/index.html ]] || "$ROOT/web/build.sh"
(cd "$ROOT" && cargo build -q -p homecamd --bin homecamd)
HOMECAMD="$ROOT/target/debug/homecamd" WEB_DIR="$ROOT/web/dist" exec node home.mjs
