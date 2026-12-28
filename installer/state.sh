# What is there already: an update asks nothing.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

look_at_what_is_here() {
  # no systemd user services here (some containers, WSL without systemd): run without them
  if ((service)) && ! systemctl --user show-environment >/dev/null 2>&1; then
    service=0
    echo "No systemd user services on this machine: setting up without them (start the home with bin/homecamd computer)."
  fi

  update=0
  if [[ -f $ENV_FILE ]]; then
    update=1
  elif ((service)) && systemctl --user is-enabled -q homecam-computer.service 2>/dev/null; then
    update=1 # set up before install.sh wrote settings: this checkout's homecam.env
  fi

  if ((update && join)); then
    # one that was turned away or taken out asks again
    grep -q '^JOIN=' "$ENV_FILE" || {
      echo "This computer has a home of its own already ($ENV_FILE). To make it a spare of another one, set it up again without that file and with a new video folder."; exit 1
    }
    "$ROOT/bin/homecamd" computer rejoin
  fi
}
