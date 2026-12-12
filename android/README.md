# homecam for Android

A phone as a homecam camera that keeps recording with the screen off (a foreground service with
a "camera is on" notification). It records exactly like the browser camera: the Rust core
(`crates/camcore`: movement detection, MP4 pieces, outbox, the link to the agent) runs inside
the app; Kotlin handles the camera (CameraX), the hardware H.264 encoder (MediaCodec), battery
and heat, and the screen.

On the phone: type the home's address (the agent on the home Wi-Fi, e.g.
`http://192.168.1.10:8766`) and where the camera is, then Start. The owner approves it on the
watch page, as with browser cameras. Place the phone sideways (landscape), plugged in; on
battery or when hot it records at 720p, 10 fps. "Let it run in the background" turns off the
phone's battery limits for the app.

## Build

Tools (no sudo) in `~/Android`: `jdk` (Temurin 21), `sdk` (platform 36, build-tools 36, NDK
30, emulator, platform-tools), `gradle`; the rustup stable toolchain with the
`x86_64-linux-android` and `aarch64-linux-android` targets.

    export JAVA_HOME=~/Android/jdk ANDROID_HOME=~/Android/sdk
    ./build-rust.sh              # the Rust core for the emulator and phones (or: x86_64, arm64-v8a)
    ./gradlew assembleRelease    # app/build/outputs/apk/release/app-release.apk (sideloaded)

The release APK is signed with the debug key: it is for installing by hand, not for a store.

## Test on the emulator

    ANDROID_AVD_HOME=~/Android/avd ~/Android/sdk/emulator/emulator -avd homecam -no-window \
      -camera-back emulated -gpu swiftshader_indirect -port 5560 &
    ~/Android/sdk/platform-tools/adb -s emulator-5560 install -r app/build/outputs/apk/release/app-release.apk

The emulator reaches this machine as `10.0.2.2` (an agent on `127.0.0.1:3095` is
`http://10.0.2.2:3095`). `adb shell input keyevent KEYCODE_SLEEP` turns the screen off;
`adb shell dumpsys deviceidle force-idle` forces Doze; `adb shell dumpsys battery unplug` and
`set level 15` fake the battery.
