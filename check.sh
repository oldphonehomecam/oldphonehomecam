#!/usr/bin/env bash
# The checks every change passes: formatting, strict clippy (warnings are errors) on the
# workspace and the web app, and the tests. Run before each commit.
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
# the web app needs rustup's stable toolchain (the wasm32 target and its clippy)
TC="${RUSTUP_STABLE:-$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin}"

cd "$ROOT"
cargo fmt --all --check
cargo clippy -q --workspace --all-targets --all-features -- -D warnings
cargo test -q --workspace --all-features
(cd web && PATH="$TC:$PATH" RUSTC="$TC/rustc" "$TC/cargo" fmt --check)
(cd web && PATH="$TC:$PATH" RUSTC="$TC/rustc" "$TC/cargo" clippy -q -- -D warnings)
echo "check: all good"
