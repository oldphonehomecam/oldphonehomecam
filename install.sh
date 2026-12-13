#!/usr/bin/env bash
# Install this checkout on a Linux machine as a home: build the programs and the web app, link the
# systemd user units and start the agent, this machine's camera and the recaps.
# Needs a Rust toolchain, and for the web app rustup stable with wasm32, wasm-bindgen, wasm-opt.
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
UNIT_DIR="$HOME/.config/systemd/user"
mkdir -p "$UNIT_DIR"
cargo build --release --manifest-path "$ROOT/Cargo.toml" -p homecamd
"$ROOT/web/build.sh"
for u in homecam-agent.service homecam-camera.service homecam-recaps.service; do
  ln -sf "$ROOT/systemd/$u" "$UNIT_DIR/$u"
done
systemctl --user daemon-reload
systemctl --user enable --now homecam-agent.service homecam-camera.service homecam-recaps.service
loginctl show-user "$USER" -p Linger | grep -q yes || loginctl enable-linger "$USER"
set -a; source "$ROOT/homecam.env"; set +a
echo "Watch on the LAN: http://$(hostname):${AGENT_HTTP##*:}/watch"
