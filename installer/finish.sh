# What to open.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

# A spare asks to join: the owner lets it in on the home's page, by the code this one shows.
how_to_let_in() {
  local code="" log="the computer's log says (journalctl --user -u homecam-computer)"
  for _ in $(seq 60); do
    ((service)) || break
    code=$(curl -s "http://127.0.0.1:${HTTP_ADDR##*:}/api/status" | sed -n 's/.*"joining":{"code":"\([0-9]*\)".*/\1/p')
    [[ -n $code ]] && break
    sleep 1
  done
  cat <<END
This computer asks to join the home. Now, on a phone or laptop:

  1. Open the home's page and log in as the owner.
  2. It says "$(hostname) wants to join as another home computer".
  3. Let it in only if it shows this code: ${code:-$log}

Then it copies everything the home has, and takes over whenever the main computer is off.
END
}

say_it_is_ready() {
  cat <<END
"$name" is ready. On a phone or laptop on this Wi-Fi, open:

    $addr

- To make it a camera: choose "Use this device as a camera", and allow the camera.
- To watch, and to approve each new camera: "Watch", then "Owner log in".
END
  if [[ -z ${NAMES_SERVER:-} ]]; then
    echo "- Without a home name, a browser camera warns once that the connection is not private: that"
    echo "  is this computer's own certificate. Choose \"Advanced\", then \"Proceed\"."
  fi
  if ((auto)); then
    echo
    echo "LAST STEP, for the person: until the owner password is set, any device on this Wi-Fi can"
    echo "join as a camera without approval. In a terminal, run:"
    echo "    $ROOT/install.sh password"
  fi
  if ((service && desktop)); then
    echo "- The bar shows homecam: a grey ring while it runs, a red dot while this computer's webcam records."
  fi
  if [[ -n $camera_name ]]; then
    echo "- This computer's webcam records as \"$camera_name\". To stop it: systemctl --user stop homecam-camera"
  fi
}

say_what_to_open() {
  set -a
  [[ -f $ENV_FILE ]] && source "$ENV_FILE"
  set +a
  ip=$(ip -4 route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p' || true)
  addr="http://${ip:-$(hostname)}:${HTTP_ADDR##*:}/"
  step "Done"
  if ((update && join)); then
    how_to_let_in
    exit 0
  fi
  if ((update)); then
    echo "Updated. The home's page: $addr"
    exit 0
  fi
  ((service)) || echo "Start the computer with: $ROOT/bin/homecamd computer"
  if ((join)); then
    how_to_let_in
    exit 0
  fi
  say_it_is_ready
}
