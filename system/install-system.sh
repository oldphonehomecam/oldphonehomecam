#!/usr/bin/env bash
# One-time root setup for homecam: install v4l2loopback and load it at boot as /dev/video10.
# Run with: sudo ./system/install-system.sh
set -euo pipefail
[[ $EUID -eq 0 ]] || { echo "run with sudo" >&2; exit 1; }
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"

pacman -S --needed --noconfirm v4l2loopback-dkms v4l2loopback-utils
install -m 644 "$HERE/v4l2loopback-modprobe.conf" /etc/modprobe.d/v4l2loopback.conf
install -m 644 "$HERE/v4l2loopback-load.conf" /etc/modules-load.d/v4l2loopback.conf

modprobe -r v4l2loopback 2>/dev/null || true
modprobe v4l2loopback
v4l2-ctl --list-devices
