# A new home: its settings, name and owner.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

# The home it belongs to: one on this Wi-Fi, or a new one.
find_home() {
  if ((join)); then
    step "Looking for your home on this Wi-Fi"
    mapfile -t homes < <("$ROOT/target/release/homecamd" computer find)
    if ((${#homes[@]} == 0)); then
      echo "No home found. Check that its computer is on, on this Wi-Fi, and up to date (./install.sh there),"
      echo "and that the firewalls let the network find it (UDP port 5353). Then run this again."
      exit 1
    fi
    pick=0
    if ((${#homes[@]} > 1)); then
      for i in "${!homes[@]}"; do printf '  %s. %s\n' "$((i + 1))" "$(cut -f3 <<<"${homes[i]}") ($(cut -f2 <<<"${homes[i]}"))"; done
      ((auto)) && {
        echo "More than one home here: run this without --name, --store and --webcam to pick one."; exit 1
      }
      n=$(ask "Which one" "1")
      if [[ ! $n =~ ^[0-9]+$ ]] || ((n < 1 || n > ${#homes[@]})); then
        echo "No such home."; exit 1
      fi
      pick=$((n - 1))
    fi
    IFS=$'\t' read -r home_id _ home <<<"${homes[pick]}"
    echo "Found $home."
  else
    # its own id: two homes on one Wi-Fi are never taken for one
    home_id="home-$(od -An -N4 -tx1 /dev/urandom | tr -d ' \n')"
  fi
}

write_settings() {
  mkdir -p "$CONF" && chmod 700 "$CONF"
  {
    echo "# This home's settings, written by install.sh. bin/homecamd reads them."
    echo "STORE_DIR=\"$store\""
    echo "HOME_ID=$home_id"
    if ((join)); then
      echo "# this computer is one of several in its home: it joins the one of that id on this Wi-Fi"
      echo "JOIN=1"
    fi
    echo "# the home's page on the Wi-Fi: plain HTTP to watch, HTTPS for cameras too"
    echo "HTTP_ADDR=$http"
    echo "HTTPS_ADDR=$https"
    echo "# a name and a real certificate for that HTTPS page, so browsers don't warn (empty: none)"
    echo "NAMES_SERVER=${NAMES_SERVER-$names}"
    if [[ -d "$ROOT/web/dist" ]]; then
      echo "WEB_DIR=\"$ROOT/web/dist\""
    fi
    if [[ -n $camera_name ]]; then
      echo "# this computer's webcam (homecam-camera.service)"
      echo "CAMERA_NAME=\"$camera_name\""
      echo "INPUT_DEV=$camera_dev"
      echo "SIZE=1280x720"
    fi
  } >"$ENV_FILE"
}

set_up_home() {
  find_home
  write_settings
  ((join)) || "$ROOT/bin/homecamd" computer name "$name"
  if ((! auto && ! join)); then
    printf '%s\n' "$pw" | "$ROOT/bin/homecamd" computer password 2>/dev/null
    unset pw
    echo "Owner password set."
  fi
}
