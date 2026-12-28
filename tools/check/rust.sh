#!/usr/bin/env bash
# Rust: strict clippy (warnings are errors), the tests, the dependencies' licenses and known holes.
source "$(dirname "$0")/lib.sh"
# the build puts the web app inside the program: a page that says nothing does for the checks
if [[ -d web ]]; then
  export HOMECAM_WEB_DIR="$ROOT/target/no-web"
  node "$TOOLS/check/no-web.mjs" "$HOMECAM_WEB_DIR"
fi
cargo clippy -q --workspace --all-targets --all-features -- -D warnings
cargo test -q --workspace --all-features
cargo-deny --log-level error --config "$CONFIG/deny.toml" check
cargo-machete --skip-target-dir . >/dev/null || {
  cargo-machete --skip-target-dir .
  exit 1
}
