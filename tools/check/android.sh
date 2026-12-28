#!/usr/bin/env bash
# The Android app: ktlint, detekt, Android Lint, the unit tests, and the Rust core's Android side.
# Needs Java 17 or newer (JAVA_HOME) and, for the last three, the SDK and NDK (ANDROID_HOME, default
# ~/Android/sdk).
source "$(dirname "$0")/lib.sh"
[[ -d android ]] || exit 0
[[ -n ${JAVA_HOME:-} || ! -d $HOME/Android/jdk ]] || export JAVA_HOME="$HOME/Android/jdk"
export PATH="${JAVA_HOME:+$JAVA_HOME/bin:}$PATH" ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/sdk}"
files '*.kt' '*.kts' | on ktlint --log-level=error
detekt=$(find "$(mise where github:detekt/detekt)" -name 'detekt-cli-*-all.jar')
java -jar "$detekt" --input android/app/src --config "$CONFIG/detekt.yml" --build-upon-default-config
if [[ ! -d $ANDROID_HOME/ndk ]]; then
  echo "note: no Android SDK and NDK here: Android Lint, the unit tests and the core's Android side aren't checked"
  exit 0
fi
(cd android && ./gradlew -q --console=plain :app:lintDebug :app:testDebugUnitTest)
ndk=$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1)
bin="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
rustup -q target add x86_64-linux-android
CC_x86_64_linux_android="$bin/x86_64-linux-android29-clang" AR_x86_64_linux_android="$bin/llvm-ar" \
  cargo clippy -q -p recorder --lib --target x86_64-linux-android -- -D warnings
