#!/usr/bin/env bash
# Builds the Rust core (crates/camcore) for Android into app/src/main/jniLibs.
# Needs the rustup stable toolchain with the x86_64-linux-android and aarch64-linux-android
# targets, and the NDK (ANDROID_HOME, default ~/Android/sdk). Pass ABIs to build only some:
# `./build-rust.sh x86_64` (the emulator) or `arm64-v8a` (phones); default both.
set -euo pipefail
cd "$(dirname "$0")"
SDK="${ANDROID_HOME:-$HOME/Android/sdk}"
NDK="${ANDROID_NDK_HOME:-$(ls -d "$SDK"/ndk/* | sort -V | tail -1)}"
BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
TC="${RUSTUP_TOOLCHAIN_DIR:-$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu}/bin"
API=29
abis=("${@:-x86_64 arm64-v8a}")
for abi in ${abis[@]}; do
  case "$abi" in
    x86_64) target=x86_64-linux-android ;;
    arm64-v8a) target=aarch64-linux-android ;;
    *) echo "unknown ABI $abi" >&2; exit 1 ;;
  esac
  cc="$BIN/${target}${API}-clang"
  up=$(echo "$target" | tr 'a-z-' 'A-Z_')
  env "CARGO_TARGET_${up}_LINKER=$cc" "CC_${target//-/_}=$cc" "AR_${target//-/_}=$BIN/llvm-ar" RUSTC="$TC/rustc" \
    "$TC/cargo" build --manifest-path ../Cargo.toml --release -p camcore --lib --target "$target"
  mkdir -p "app/src/main/jniLibs/$abi"
  cp "../target/$target/release/libcamcore.so" "app/src/main/jniLibs/$abi/"
  ls -l "app/src/main/jniLibs/$abi/libcamcore.so"
done
