# Building.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

build() {
  step "Building (a few minutes the first time)"
  "$ROOT/web/build.sh" >/dev/null
  # rust-toolchain.toml counts from this folder
  (
    cd "$ROOT" || exit
    HOMECAM_WEB_DIR="$ROOT/web/dist" cargo build --release -p homecamd --bin homecamd --features embed-web
    if ((with_see)) || [[ -x target/release/homecamd-recognition ]]; then
      cargo build --release -p recognition
    fi
  )
  echo "Built."
}
