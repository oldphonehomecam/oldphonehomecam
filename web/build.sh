#!/usr/bin/env bash
# Builds the web app into web/dist (what the server serves as WEB_DIR), or into the new folder
# given as $1.
# Needs rustup (it installs the version in rust-toolchain.toml), wasm-bindgen-cli 0.2.130 and wasm-opt
# (binaryen); brotli and gzip for the precompressed copies.
set -euo pipefail
OUT="${1:+$(realpath -m "$1")}"
cd "$(dirname "$0")"
TARGET="${CARGO_TARGET_DIR:-target}"
# rustup's own toolchain (rust-toolchain.toml), whatever the machine (x86_64, arm64), past any shims
TC="${RUSTUP_TOOLCHAIN_DIR:-$(dirname "$(env -u RUSTUP_TOOLCHAIN rustup which rustc)")/..}/bin"
RUSTC="$TC/rustc" "$TC/cargo" build --release
if [ -z "$OUT" ]; then
  OUT=dist
  rm -rf dist
fi
mkdir "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" --out-name app "$TARGET"/wasm32-unknown-unknown/release/web.wasm
wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-reference-types -o "$OUT/app_bg.wasm" "$OUT/app_bg.wasm"
cat styles/*.css >"$OUT/style.css"
cp -R index.html manifest.webmanifest icons "$OUT/"
for f in "$OUT"/*.{wasm,js,css,html,webmanifest} "$OUT"/icons/*.svg; do
  brotli -f -q 11 -k "$f" 2>/dev/null || true
  gzip -f -9 -k "$f"
done
find "$OUT" -maxdepth 1 -printf '%s %f\n' | sort -k2
