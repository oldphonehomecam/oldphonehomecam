# The tools it needs: what's missing, and stop if anything is.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

# What building needs, on top of what running does.
check_build_tools() {
  have cargo && have rustup || missing+=("Rust: https://rustup.rs")
  # in this folder rustup installs the version and the target rust-toolchain.toml names
  if have rustup && ! (cd "$ROOT" && rustup target list --installed) | grep -x wasm32-unknown-unknown >/dev/null; then
    missing+=("the wasm target: rustup target add wasm32-unknown-unknown")
  fi
  want_wb=$(grep -A1 '^name = "wasm-bindgen"$' "$ROOT/web/Cargo.lock" | sed -n 's/^version = "\(.*\)"/\1/p')
  if ! have wasm-bindgen || [[ $(wasm-bindgen --version) != *" $want_wb"* ]]; then
    missing+=("wasm-bindgen $want_wb: cargo install wasm-bindgen-cli --version $want_wb")
  fi
  have wasm-opt || missing+=("wasm-opt: the binaryen package")
  have gzip || missing+=("gzip")
  have cc || missing+=("a C compiler (cc)")
  have git || missing+=("git")
}

# Recaps, webcams and Wi-Fi cameras need it.
check_ffmpeg() {
  has_ffmpeg=1
  ffmpeg_note=""
  if ! have ffmpeg; then
    has_ffmpeg=0
    ffmpeg_note="ffmpeg is not installed: phone and browser cameras work right away; install ffmpeg (with libx264) later for daily recaps, local webcams, and Wi-Fi cameras."
  elif ! ffmpeg -hide_banner -encoders 2>/dev/null | grep libx264 >/dev/null; then
    has_ffmpeg=0
    ffmpeg_note="ffmpeg lacks libx264 (Fedora's own can't encode H.264; RPM Fusion's can): phone and browser cameras work right away; install libx264-enabled ffmpeg for recaps and webcams."
  fi
}

check_tools() {
  step "Checking the tools"
  missing=()
  # a 64-bit Raspberry Pi can run a 32-bit system, whose kernel still says aarch64
  if [[ $(getconf LONG_BIT) != 64 ]]; then
    echo "This system is 32-bit: Old Phone Home Cam needs a 64-bit one (on a Raspberry Pi: Raspberry Pi OS, 64-bit)."
    exit 1
  fi
  prebuilt=0
  if [[ -f $ROOT/PREBUILT ]]; then
    prebuilt=1
    made_for=$(sed -n 's/^arch=//p' "$ROOT/PREBUILT")
    if [[ $made_for != "$(uname -m)" ]]; then
      echo "This package is for $made_for, and this computer is $(uname -m): get the other one."
      exit 1
    fi
  fi
  ((prebuilt)) || check_build_tools
  check_ffmpeg
  if ((! has_ffmpeg)) && [[ -n $webcam ]]; then
    missing+=("ffmpeg with libx264 (required for --webcam)")
  fi
  if ((${#missing[@]})); then
    echo "Install these first, then run this again:"
    printf '  - %s\n' "${missing[@]}"
    exit 1
  fi
  echo "All there."
  if [[ -n $ffmpeg_note ]]; then echo "Note: $ffmpeg_note"; fi
}
