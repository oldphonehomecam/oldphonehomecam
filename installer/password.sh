# The owner password alone, for a home already set up (the person types it, not an AI agent).
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

set_password() {
  [[ -f $ENV_FILE ]] || {
    echo "Set up the home first: $0"; exit 1
  }
  [[ -t 0 ]] || {
    echo "Run this in a terminal yourself: it asks for the password."; exit 1
  }
  ask_password
  printf '%s\n' "$pw" | "$ROOT/bin/homecamd" computer password 2>/dev/null
  unset pw
  ((service)) && systemctl --user try-restart homecam-computer.service 2>/dev/null || true
  echo "Owner password set."
}
