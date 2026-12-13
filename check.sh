#!/usr/bin/env bash
# The checks every change passes: formatting, strict clippy (warnings are errors) on the
# workspace, the web app and the Android core (when the NDK is there), and the tests. Run before
# each commit.
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
# clippy runs on rustup's stable toolchain (the newest lints, the wasm32 and Android targets),
# in its own target folder so it does not rebuild the release binaries
TC="${RUSTUP_STABLE:-$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin}"
clippy() { PATH="$TC:$PATH" RUSTC="$TC/rustc" "$TC/cargo" clippy -q --target-dir "$ROOT/target/stable" "$@"; }

cd "$ROOT"
cargo fmt --all --check
clippy --workspace --all-targets --all-features -- -D warnings
cargo test -q --workspace --all-features
(cd web && PATH="$TC:$PATH" RUSTC="$TC/rustc" "$TC/cargo" fmt --check)
(cd web && PATH="$TC:$PATH" RUSTC="$TC/rustc" "$TC/cargo" clippy -q -- -D warnings)
# the Android-only code (camcore's JNI side) compiles only for Android
NDK="$(ls -d "${ANDROID_HOME:-$HOME/Android/sdk}"/ndk/* 2>/dev/null | sort -V | tail -1)"
if [ -n "$NDK" ]; then
  BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
  CC_x86_64_linux_android="$BIN/x86_64-linux-android29-clang" AR_x86_64_linux_android="$BIN/llvm-ar" \
    clippy -p camcore --lib --target x86_64-linux-android -- -D warnings
fi
echo "check: all good"
