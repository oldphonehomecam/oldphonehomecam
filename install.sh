#!/usr/bin/env bash
# shellcheck disable=SC2034,SC2154 # the parts in installer/ set and read these too
# Set up this machine as a home: check the tools, ask the home's name, where to keep the video,
# whether to use this machine's webcam, and the owner password; build the programs and the web
# app; run the home computer (and the webcam) as systemd user services, with a sign on the desktop's bar
# (homecam-tray: red while the webcam records); say which address to open.
# Run it again to update: it rebuilds and restarts what runs, and asks nothing.
# From a ready-made package (bin/package) it builds nothing, and needs only ffmpeg.
#   --no-service      set up without systemd: run `bin/homecamd computer` yourself
#   --check           only check the tools: what's missing, and exit 1 if anything is
#   --with-see        also build optional homecamd-recognition (AI recognition; off by default)
# For an AI agent, which can't answer questions (AGENTS.md): any of these sets the home up
# without asking; it never runs sudo (it prints what the person should run) and leaves the owner
# password for the person:
#   --name NAME       the home's name (default Home)
#   --store DIR       where to keep the video (default ~/Videos/homecam)
#   --webcam NAME|no  use this computer's webcam (or a Raspberry Pi's own camera) as a camera
#                     named NAME (default no)
#   ./install.sh password   set or change the owner password (typed by the person, hidden)
#   ./install.sh link       link this home computer to your account to watch from outside
#   --join            a home that has a home computer already: this one joins it as a spare, which
#                     keeps a copy of everything and takes over when the main one is off
# HTTP_ADDR / HTTPS_ADDR in the environment pick other ports (defaults 0.0.0.0:8766 / :8767).
# NAMES_SERVER picks who gives the home's page its name and real certificate (default ours; set
# it empty for none: browser cameras then accept a warning once).
set -euo pipefail
# rustup's tools, also in a shell that started before rustup was installed
[[ -d $HOME/.cargo/bin ]] && PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/homecam"
ENV_FILE="$CONF/homecam.env"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
# the parts, each with the functions called below
for part in "$ROOT"/installer/*.sh; do source "$part"; done

service=1 auto=0 only="" name="" store="" webcam="" join=0 with_see=0
parse_options "$@"
if [[ $only == password ]]; then
  set_password
  exit 0
fi
if [[ $only == link ]]; then
  link_home
  exit 0
fi
look_at_what_is_here
check_tools
if [[ $only == check ]]; then exit 0; fi
# the sign on the bar, where there is a desktop
desktop=0
[[ -z ${WAYLAND_DISPLAY:-}${DISPLAY:-} ]] || desktop=1
((update)) || ask_about_home
open_firewall
add_names
((prebuilt)) || build
((update)) || set_up_home
((! service)) || start_services
say_what_to_open
