#!/usr/bin/env bash
# The web app: clippy as it ships (wasm), its tests on this machine.
source "$(dirname "$0")/lib.sh"
[[ -d web ]] || exit 0
cd web
cargo clippy -q -- -D warnings
cargo test -q --target "$(rustc -vV | sed -n 's/^host: //p')" --target-dir target/host
cargo-deny --log-level error --config "$CONFIG/deny.toml" check
