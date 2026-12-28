# Old Phone Home Cam for Android

A phone as a homecam camera that keeps recording with the screen off (a foreground service whose
notification says "Camera on" or "Recording a video" and has "Stop camera"). The screen is
docs/design/06-android.md. It records exactly like the browser camera: the Rust core
(`crates/recorder`: movement detection, MP4 pieces, outbox, the link to the home computer) runs inside
the app; Kotlin handles the camera (CameraX), the hardware H.264 encoder (MediaCodec), battery
and heat, and the screen.

On the phone: it finds the home on its Wi-Fi by itself (the home computer announces `_homecam._tcp` over
mDNS; Android's `NsdManager` looks), so only the camera's name is typed, then Start. When no home
answers, type the home's address (the home computer on the home Wi-Fi, e.g. `http://192.168.1.10:8766`). The owner approves it on the
watch page, as with browser cameras.

If the home computer doesn't answer within 10 s (the phone is away, or the address is unknown), a phone
that joined before starts anyway: it records into itself and sends once it finds the home. A new
phone is offered our server: the owner logs in there on the phone, picks the home, and the
server approves the camera on the home computer (now, or when the home computer links next) and gives the
phone the home computer's addresses on the home network. The video never goes through the server. The
phone keeps looking for the home meanwhile. The server's address must be HTTPS (plain HTTP only
to the emulator's host, for testing). Place the phone sideways (landscape), plugged in; on
battery or when hot it records at 720p, 10 fps. "Open the battery list" opens Android's list of
apps whose battery is limited, where the person picks the app (Google Play restricts asking
directly).

## Build

Tools (no sudo) in `~/Android`: `jdk` (Temurin 21), `sdk` (platform 36, build-tools 36, NDK
30, emulator, platform-tools), `gradle`; the rustup stable toolchain with the
`x86_64-linux-android`, `aarch64-linux-android` and `armv7-linux-androideabi` targets.

    export JAVA_HOME=~/Android/jdk ANDROID_HOME=~/Android/sdk
    ./build-rust.sh              # the Rust core for the emulator and phones (or: x86_64, arm64-v8a, armeabi-v7a)
    ./gradlew assembleRelease    # app/build/outputs/apk/release/app-release.apk (sideloaded)
    ./gradlew bundleRelease      # app/build/outputs/bundle/release/app-release.aab (Google Play)

Release builds are signed with the Play upload key when `~/.config/oldphonehomecam/upload-key.properties`
names it (storeFile, storePassword, keyAlias, keyPassword; never in the repo), else with the debug
key, for installing by hand. Google Play re-signs what it ships with the app's own key (Play App
Signing). The app's id on Play is `com.oldphonehomecam.app`; the code's package stays `app.homecam`.

## Test on the emulator

    ANDROID_AVD_HOME=~/Android/avd ~/Android/sdk/emulator/emulator -avd homecam -no-window \
      -camera-back emulated -gpu swiftshader_indirect -port 5560 &
    ~/Android/sdk/platform-tools/adb -s emulator-5560 install -r app/build/outputs/apk/release/app-release.apk

The emulator reaches this machine as `10.0.2.2` (a home computer on `127.0.0.1:3095` is
`http://10.0.2.2:3095`). `adb shell input keyevent KEYCODE_SLEEP` turns the screen off;
`adb shell dumpsys deviceidle force-idle` forces Doze; `adb shell dumpsys battery unplug` and
`set level 15` fake the battery.
