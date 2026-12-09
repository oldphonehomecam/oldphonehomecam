#!/usr/bin/env bash
# User-level install: link systemd user units and start them.
# Prerequisite (once): sudo ./system/install-system.sh
# Close the Alfred tab (or stop its camera) first so the webcam is free.
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
UNIT_DIR="$HOME/.config/systemd/user"
mkdir -p "$UNIT_DIR"
chmod +x "$ROOT"/bin/*
"$ROOT/bin/homecam-motionbox" build >/dev/null   # the motionbox image (about 2 min the first time)
for u in "$ROOT"/systemd/*; do ln -sf "$u" "$UNIT_DIR/$(basename "$u")"; done
systemctl --user daemon-reload
systemctl --user enable --now homecam-recorder.service homecam-viewer.service homecam-finalize.timer homecam-prune.timer homecam-motionbox.service
loginctl show-user "$USER" -p Linger | grep -q yes || loginctl enable-linger "$USER"
systemctl --user --no-pager status homecam-recorder.service | head -5
echo "History viewer: http://127.0.0.1:8765"
