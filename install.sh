#!/usr/bin/env bash
# Set up this machine as a home: check the tools, ask the home's name, where to keep the video,
# whether to use this machine's webcam, and the owner password; build the programs and the web
# app; run the agent (and the webcam) as systemd user services, with a sign on the desktop's bar
# (homecam-tray: red while the webcam records); say which address to open.
# Run it again to update: it rebuilds and restarts what runs, and asks nothing.
#   --no-service   set up without systemd: run `bin/homecamd agent` yourself
# AGENT_HTTP / AGENT_HTTPS in the environment pick other ports (defaults 0.0.0.0:8766 / :8767).
# NAMES_SERVER picks who gives the home's page its name and real certificate (default ours; set
# it empty for none: browser cameras then accept a warning once).
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
CONF="${XDG_CONFIG_HOME:-$HOME/.config}/homecam"
ENV_FILE="$CONF/homecam.env"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
service=1
[[ ${1:-} == --no-service ]] && service=0

step() { printf '\n== %s\n' "$*"; }
ask() { # ask <question> <default>: the answer, or the default
  local a
  read -rp "$1 [$2]: " a || true
  printf '%s' "${a:-$2}"
}
have() { command -v "$1" >/dev/null; }

# --- 1. what is there already: an update asks nothing
update=0
if [[ -f $ENV_FILE ]]; then
  update=1
elif ((service)) && systemctl --user is-enabled -q homecam-agent.service 2>/dev/null; then
  update=1 # set up before install.sh wrote settings: this checkout's homecam.env
fi

# --- 2. the tools
step "Checking the tools"
missing=()
have cargo && have rustup || missing+=("Rust: https://rustup.rs")
if have rustup && ! rustup target list --installed | grep -qx wasm32-unknown-unknown; then
  missing+=("the wasm target: rustup target add wasm32-unknown-unknown")
fi
want_wb=$(grep -A1 '^name = "wasm-bindgen"$' "$ROOT/web/Cargo.lock" | sed -n 's/^version = "\(.*\)"/\1/p')
if ! have wasm-bindgen || [[ $(wasm-bindgen --version) != *" $want_wb"* ]]; then
  missing+=("wasm-bindgen $want_wb: cargo install wasm-bindgen-cli --version $want_wb")
fi
have wasm-opt || missing+=("wasm-opt: the binaryen package")
have gzip || missing+=("gzip")
if ((${#missing[@]})); then
  echo "Install these first, then run this again:"
  printf '  - %s\n' "${missing[@]}"
  exit 1
fi
echo "All there."

# --- 3. a new home: the questions (the password is kept for after the build)
if ((!update)); then
  step "About this home"
  name=$(ask "Name this home, as the family will see it" "Home")
  store=$(ask "Where to keep the video" "$HOME/Videos/homecam")
  store="${store/#\~/$HOME}"
  webcam=$(ask "Use this computer's webcam as a camera too? It records while this computer is on (y/n)" "n")
  cam_name=""
  if [[ $webcam == [yY]* ]]; then
    [[ -e /dev/video0 ]] || { echo "No webcam found (/dev/video0). Run this again and answer n."; exit 1; }
    have ffmpeg || { echo "The webcam needs ffmpeg: install it, then run this again."; exit 1; }
    cam_name=$(ask "Name the webcam, by where it is" "Office")
  fi
  http="${AGENT_HTTP:-0.0.0.0:8766}" https="${AGENT_HTTPS:-0.0.0.0:8767}"
  for p in "${http##*:}" "${https##*:}"; do
    if ss -ltn 2>/dev/null | grep -q ":$p\b"; then
      echo "Port $p is in use by another program. Pick others, like:"
      echo "  AGENT_HTTP=0.0.0.0:8866 AGENT_HTTPS=0.0.0.0:8867 $0"
      exit 1
    fi
  done
  echo
  echo "The owner password approves new cameras and changes settings. Keep it somewhere safe."
  while :; do
    read -rsp "Choose the owner password (10 characters or more): " pw || exit 1
    echo
    if ((${#pw} < 10)); then echo "Too short."; continue; fi
    read -rsp "Type it again: " pw2 || exit 1
    echo
    [[ $pw == "$pw2" ]] && break
    echo "They differ; again."
  done
  unset pw2
fi

# --- the firewall: where ufw is on (Omarchy turns it on), other devices can't reach the home's
# page until its ports are open to this network
lan_net() { ip -4 route show scope link proto kernel dev "$(ip -4 route show default | awk '{print $5; exit}')" 2>/dev/null | awk '{print $1; exit}'; }
if have ufw && systemctl is-active -q ufw 2>/dev/null; then
  net=$(lan_net)
  if ((update)); then
    set -a; if [[ -f $ENV_FILE ]]; then source "$ENV_FILE"; else source "$ROOT/homecam.env"; fi; set +a
    http="${AGENT_HTTP:-0.0.0.0:8766}" https="${AGENT_HTTPS:-0.0.0.0:8767}"
  fi
  rule="sudo ufw allow from ${net:-<this network>} to any port ${http##*:},${https##*:} proto tcp comment homecam"
  if ((!update)) && [[ -n $net ]]; then
    step "The firewall"
    echo "This computer's firewall (ufw) keeps phones and other computers away from the home's page."
    if [[ $(ask "Open ports ${http##*:} and ${https##*:} to this network only ($net)? It asks for your password (y/n)" "y") == [yY]* ]]; then
      $rule && sudo ufw allow from "$net" to any port 5353 proto udp comment homecam-discovery && echo "Opened."
    else
      echo "Phones won't reach this home until you run: $rule"
    fi
  else
    echo "Note: the firewall (ufw) is on. If phones can't reach this home: $rule"
  fi
fi

# --- home names: a home set up before them gets them on update
names=https://api.oldphonehomecam.com
if ((update)) && [[ -f $ENV_FILE ]] && ! grep -q '^NAMES_SERVER=' "$ENV_FILE"; then
  printf '%s\n' "# a name and a real certificate for the HTTPS page, so browsers don't warn (empty: none)" "NAMES_SERVER=$names" >>"$ENV_FILE"
  echo "Browser cameras: the home's page now gets a real certificate (NAMES_SERVER in $ENV_FILE)."
fi

# --- 4. build
step "Building (a few minutes the first time)"
cargo build --release --manifest-path "$ROOT/Cargo.toml" -p homecamd
"$ROOT/web/build.sh" >/dev/null
echo "Built."

# --- 5. a new home: its settings, name and owner
if ((!update)); then
  mkdir -p "$CONF" && chmod 700 "$CONF"
  {
    echo "# This home's settings, written by install.sh. bin/homecamd reads them."
    echo "STORE_DIR=\"$store\""
    echo "SITE=home"
    echo "# the home's page on the Wi-Fi: plain HTTP to watch, HTTPS for cameras too"
    echo "AGENT_HTTP=$http"
    echo "AGENT_HTTPS=$https"
    echo "# a name and a real certificate for that HTTPS page, so browsers don't warn (empty: none)"
    echo "NAMES_SERVER=${NAMES_SERVER-$names}"
    echo "WEB_DIR=\"$ROOT/web/dist\""
    if [[ -n $cam_name ]]; then
      echo "# this computer's webcam (homecam-camera.service)"
      echo "CAM_NAME=\"$cam_name\""
      echo "INPUT_DEV=/dev/video0"
      echo "SIZE=1280x720"
    fi
  } >"$ENV_FILE"
  "$ROOT/bin/homecamd" agent name "$name"
  printf '%s\n' "$pw" | "$ROOT/bin/homecamd" agent password 2>/dev/null
  unset pw
  echo "Owner password set."
fi

# --- 6. run
add_units() { # write the units with this checkout's path, then enable and start them
  mkdir -p "$UNIT_DIR"
  for u in "$@"; do
    rm -f "$UNIT_DIR/$u" # never write through a link into the checkout
    sed "s#%h/projects/homecam#$ROOT#g" "$ROOT/systemd/$u" >"$UNIT_DIR/$u"
  done
  systemctl --user daemon-reload
  systemctl --user enable --now "$@"
}
# the sign on the bar, where there is a desktop (and pinned on Omarchy's bar, which hides others)
desktop=0
[[ -n ${WAYLAND_DISPLAY:-}${DISPLAY:-} ]] && desktop=1
pin_on_bar() {
  local f="${XDG_CONFIG_HOME:-$HOME/.config}/omarchy/shell.json"
  have omarchy && have jq && [[ -f $f ]] || return 0
  jq -e '.bar.layout.right[]? | select(.id == "omarchy.tray") | .pinned | index("homecam")' "$f" >/dev/null && return 0
  local t
  t=$(mktemp) && jq '(.bar.layout.right[]? | select(.id == "omarchy.tray") | .pinned) |= ((. // []) + ["homecam"])' "$f" >"$t" && mv "$t" "$f" && echo "Pinned homecam on the bar."
}
if ((service)); then
  step "Starting"
  if ((update)); then
    systemctl --user daemon-reload # the units may have changed with this checkout
    for u in homecam-agent homecam-camera homecam-recaps homecam-tray; do
      if systemctl --user is-active -q "$u"; then systemctl --user restart "$u" && echo "Restarted $u."; fi
    done
    if ((desktop)) && [[ ! -e $UNIT_DIR/homecam-tray.service ]]; then
      add_units homecam-tray.service && pin_on_bar && echo "Added the sign on the bar (homecam-tray)."
    fi
  else
    units=(homecam-agent.service homecam-recaps.service)
    [[ -n $cam_name ]] && units+=(homecam-camera.service)
    ((desktop)) && units+=(homecam-tray.service)
    add_units "${units[@]}"
    ((desktop)) && pin_on_bar
    if ! loginctl show-user "$USER" -p Linger 2>/dev/null | grep -q yes; then
      echo "Keeping homecam running when you log out (loginctl enable-linger)."
      loginctl enable-linger "$USER"
    fi
  fi
fi

# --- 7. what to open
set -a
if [[ -f $ENV_FILE ]]; then source "$ENV_FILE"; else source "$ROOT/homecam.env"; fi
set +a
ip=$(ip -4 route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p')
addr="http://${ip:-$(hostname)}:${AGENT_HTTP##*:}/"
step "Done"
if ((update)); then
  echo "Updated. The home's page: $addr"
  exit 0
fi
((service)) || echo "Start the agent with: $ROOT/bin/homecamd agent"
cat <<END
"$name" is ready. On a phone or laptop on this Wi-Fi, open:

    $addr

- To make it a camera: choose "Use this device as a camera". The browser then warns once
  that the connection is not private: that is this computer's own certificate. Choose
  "Advanced", then "Proceed", and allow the camera.
- To watch, and to approve each new camera: "Watch", then "Owner log in".
END
if ((service && desktop)); then
  echo "- The bar shows homecam: a grey ring while it runs, a red dot while this computer's webcam records."
fi
if [[ -n $cam_name ]]; then
  echo "- This computer's webcam records as \"$cam_name\". To stop it: systemctl --user stop homecam-camera"
fi
