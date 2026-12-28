# Running it.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

# Write the units with this checkout's path, then enable and start them.
add_units() {
  mkdir -p "$UNIT_DIR"
  for u in "$@"; do
    rm -f "$UNIT_DIR/$u" # never write through a link into the checkout
    sed "s#%h/projects/homecam#$ROOT#g" "$ROOT/systemd/$u" >"$UNIT_DIR/$u"
  done
  systemctl --user daemon-reload
  systemctl --user enable --now "$@"
}

# The sign, pinned on Omarchy's bar, which hides others.
pin_on_bar() {
  local f="${XDG_CONFIG_HOME:-$HOME/.config}/omarchy/shell.json"
  have omarchy && have jq && [[ -f $f ]] || return 0
  jq -e '.bar.layout.right[]? | select(.id == "omarchy.tray") | .pinned | index("homecam")' "$f" >/dev/null && return 0
  local t
  t=$(mktemp) && jq '(.bar.layout.right[]? | select(.id == "omarchy.tray") | .pinned) |= ((. // []) + ["homecam"])' "$f" >"$t" && mv "$t" "$f" && echo "Pinned homecam on the bar."
}

restart_what_runs() {
  systemctl --user daemon-reload # the units may have changed with this checkout
  for u in homecam-computer homecam-camera homecam-recaps homecam-tray; do
    if systemctl --user is-active -q "$u"; then systemctl --user restart "$u" && echo "Restarted $u."; fi
  done
  if ((desktop)) && [[ ! -e $UNIT_DIR/homecam-tray.service ]]; then
    if add_units homecam-tray.service && pin_on_bar; then echo "Added the sign on the bar (homecam-tray)."; fi
  fi
}

add_services() {
  # Install recaps as an hourly timer (0 MB idle RAM) instead of a resident daemon
  mkdir -p "$UNIT_DIR"
  rm -f "$UNIT_DIR/homecam-recaps-once.service"
  sed "s#%h/projects/homecam#$ROOT#g" "$ROOT/systemd/homecam-recaps-once.service" >"$UNIT_DIR/homecam-recaps-once.service"
  units=(homecam-computer.service homecam-recaps.timer)
  [[ -n $camera_name ]] && units+=(homecam-camera.service)
  ((desktop)) && units+=(homecam-tray.service)
  add_units "${units[@]}"
  if ((desktop)); then pin_on_bar; fi
}

start_services() {
  step "Starting"
  if ((update)); then restart_what_runs; else add_services; fi
  # without this it stops when the person logs out, and nothing starts it after a restart
  if ! loginctl show-user "$USER" -p Linger 2>/dev/null | grep yes >/dev/null; then
    if loginctl enable-linger "$USER" 2>/dev/null; then
      echo "It keeps running when you log out, and starts with the computer."
    else
      echo
      echo "ONE MORE COMMAND, so it runs when you're logged out and starts with the computer:"
      echo "    sudo loginctl enable-linger $USER"
    fi
  fi
}
