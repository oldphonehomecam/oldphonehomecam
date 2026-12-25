#!/usr/bin/env bash
# Builds the web app into web/dist (what the server serves as WEB_DIR), or into the new folder
# given as $1.
# Needs the rustup stable toolchain with the wasm32-unknown-unknown target, wasm-bindgen-cli
# 0.2.130 and wasm-opt (binaryen); brotli and gzip for the precompressed copies.
set -euo pipefail
OUT="${1:+$(realpath -m "$1")}"
cd "$(dirname "$0")"
TARGET="${CARGO_TARGET_DIR:-target}"
# rustup's own stable toolchain, whatever the machine (x86_64, arm64), past any shims
TC="${RUSTUP_TOOLCHAIN_DIR:-$(dirname "$(rustup which --toolchain stable rustc)")/..}/bin"
RUSTC="$TC/rustc" "$TC/cargo" build --release
if [ -z "$OUT" ]; then
  OUT=dist
  rm -rf dist
fi
mkdir "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" --out-name app "$TARGET"/wasm32-unknown-unknown/release/web.wasm
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-reference-types -o "$OUT/app_bg.wasm" "$OUT/app_bg.wasm"
cp -r index.html style.css manifest.webmanifest icons "$OUT/"
for f in "$OUT"/*.{wasm,js,css,html,webmanifest} "$OUT"/icons/*.svg; do
  brotli -f -q 11 -k "$f" 2>/dev/null || true
  gzip -f -9 -k "$f"
done
ls -l "$OUT" | awk '{print $5, $9}'
