#!/usr/bin/env bash
# Builds the web app into web/dist (what the server serves as WEB_DIR).
# Needs the rustup stable toolchain with the wasm32-unknown-unknown target, wasm-bindgen-cli
# 0.2.130 and wasm-opt (binaryen); brotli and gzip for the precompressed copies.
set -euo pipefail
cd "$(dirname "$0")"
# rustup's own stable toolchain, whatever the machine (x86_64, arm64), past any shims
TC="${RUSTUP_TOOLCHAIN_DIR:-$(dirname "$(rustup which --toolchain stable rustc)")/..}/bin"
RUSTC="$TC/rustc" "$TC/cargo" build --release
rm -rf dist && mkdir -p dist
wasm-bindgen --target web --no-typescript --out-dir dist --out-name app target/wasm32-unknown-unknown/release/web.wasm
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-reference-types -o dist/app_bg.wasm dist/app_bg.wasm
cp -r index.html style.css manifest.webmanifest icons dist/
for f in dist/*.{wasm,js,css,html,webmanifest} dist/icons/*.svg; do
  brotli -f -q 11 -k "$f" 2>/dev/null || true
  gzip -f -9 -k "$f"
done
ls -l dist | awk '{print $5, $9}'
