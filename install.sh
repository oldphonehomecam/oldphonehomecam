#!/usr/bin/env bash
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
service=1 auto=0 only="" name="" store="" webcam="" join=0 with_see=0
while (($#)); do
  case $1 in
    --no-service) service=0 ;;
    --check) only=check ;;
    --join) join=1 ;;
    --with-see) with_see=1 ;;
    password) only=password ;;
    --name | --store | --webcam)
      [[ $# -ge 2 ]] || {
        echo "$1 needs a value"; exit 2
      }
      auto=1
      case $1 in --name) name=$2 ;; --store) store=$2 ;; --webcam) webcam=$2 ;; esac
      shift
      ;;
    -h | --help)
      sed -n '2,/^set -euo/{/^#/s/^# \{0,1\}//p}' "$0"; exit 0
      ;;
    *)
      echo "Unknown option: $1 (see --help)"; exit 2
      ;;
  esac
  shift
done
[[ $webcam == [nN][oO] ]] && webcam="" # --webcam no

step() { printf '\n== %s\n' "$*"; }
ask() { # ask <question> <default>: the answer, or the default
  local a
  read -rp "$1 [$2]: " a || true
  printf '%s' "${a:-$2}"
}
have() { command -v "$1" >/dev/null; }
# what the webcam program reads: a Raspberry Pi's own camera (its /dev/video* don't give pictures),
# else the first webcam; nothing when there is none
find_webcam() {
  if have rpicam-hello && rpicam-hello --list-cameras 2>&1 | grep '^0 : ' >/dev/null; then
    echo rpicam
  elif [[ -e /dev/video0 ]]; then
    echo /dev/video0
  fi
}
ask_password() { # into $pw: typed twice, hidden
  echo "The owner password approves new cameras and changes settings. Keep it somewhere safe."
  while :; do
    read -rsp "Choose the owner password (10 characters or more): " pw || exit 1
    echo
    if ((${#pw} < 10)); then
      echo "Too short."; continue
    fi
    read -rsp "Type it again: " pw2 || exit 1
    echo
    [[ $pw == "$pw2" ]] && break
    echo "They differ; again."
  done
  unset pw2
}

# --- the owner password alone, for a home already set up (the person types it, not an AI agent)
if [[ $only == password ]]; then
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
  exit 0
fi

# no systemd user services here (some containers, WSL without systemd): run without them
if ((service)) && ! systemctl --user show-environment >/dev/null 2>&1; then
  service=0
  echo "No systemd user services on this machine: setting up without them (start the home with bin/homecamd computer)."
fi

# --- 1. what is there already: an update asks nothing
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

# --- 2. the tools
step "Checking the tools"
missing=()
# a 64-bit Raspberry Pi can run a 32-bit system, whose kernel still says aarch64
if [[ $(getconf LONG_BIT) != 64 ]]; then
  echo "This system is 32-bit: Old Phone Home Cam needs a 64-bit one (on a Raspberry Pi: Raspberry Pi OS, 64-bit)."
  exit 1
fi
prebuilt=0
if [[ -f $ROOT/PREBUILT ]]; then
  prebuilt=1
  made_for=$(sed -n 's/^arch=//p' "$ROOT/PREBUILT")
  if [[ $made_for != "$(uname -m)" ]]; then
    echo "This package is for $made_for, and this computer is $(uname -m): get the other one."
    exit 1
  fi
fi
if ((! prebuilt)); then # what building needs, on top of what running does
  have cargo && have rustup || missing+=("Rust: https://rustup.rs")
  # in this folder rustup installs the version and the target rust-toolchain.toml names
  if have rustup && ! (cd "$ROOT" && rustup target list --installed) | grep -x wasm32-unknown-unknown >/dev/null; then
    missing+=("the wasm target: rustup target add wasm32-unknown-unknown")
  fi
  want_wb=$(grep -A1 '^name = "wasm-bindgen"$' "$ROOT/web/Cargo.lock" | sed -n 's/^version = "\(.*\)"/\1/p')
  if ! have wasm-bindgen || [[ $(wasm-bindgen --version) != *" $want_wb"* ]]; then
    missing+=("wasm-bindgen $want_wb: cargo install wasm-bindgen-cli --version $want_wb")
  fi
  have wasm-opt || missing+=("wasm-opt: the binaryen package")
  have gzip || missing+=("gzip")
  have cc || missing+=("a C compiler (cc)")
  have git || missing+=("git")
fi
has_ffmpeg=1
ffmpeg_note=""
if ! have ffmpeg; then
  has_ffmpeg=0
  ffmpeg_note="ffmpeg is not installed: phone and browser cameras work right away; install ffmpeg (with libx264) later for daily recaps, local webcams, and Wi-Fi cameras."
elif ! ffmpeg -hide_banner -encoders 2>/dev/null | grep libx264 >/dev/null; then
  has_ffmpeg=0
  ffmpeg_note="ffmpeg lacks libx264 (Fedora's own can't encode H.264; RPM Fusion's can): phone and browser cameras work right away; install libx264-enabled ffmpeg for recaps and webcams."
fi
if ((! has_ffmpeg)) && [[ -n $webcam ]]; then
  missing+=("ffmpeg with libx264 (required for --webcam)")
fi
if ((${#missing[@]})); then
  echo "Install these first, then run this again:"
  printf '  - %s\n' "${missing[@]}"
  exit 1
fi
echo "All there."
[[ -n $ffmpeg_note ]] && echo "Note: $ffmpeg_note"
[[ $only == check ]] && exit 0

# --- 3. a new home: the questions (the password is kept for after the build)
if ((! update)); then
  step "About this home"
  camera_name=""
  if ((! auto && ! join)); then
    [[ $(ask "Does your home have a home computer already, and this one is to be its spare? (y/n)" "n") == [yY]* ]] && join=1
  fi
  if ((join)); then
    name=$(hostname) store=${store:-$HOME/Videos/homecam} camera_name=$webcam
    if ((! auto)); then store=$(ask "Where to keep its copy of the video" "$store"); fi
  elif ((auto)); then
    name=${name:-Home} store=${store:-$HOME/Videos/homecam} camera_name=$webcam
  else
    name=$(ask "Name this home, as the family will see it" "Home")
    store=$(ask "Where to keep the video" "$HOME/Videos/homecam")
    webcam=$(ask "Use this computer's webcam as a camera too? It records while this computer is on (y/n)" "n")
    if [[ $webcam == [yY]* ]]; then
      camera_name=$(ask "Name the webcam, by where it is" "Office")
    fi
  fi
  store="${store/#\~/$HOME}"
  if ((${#name} < 1 || ${#name} > 60)); then
    echo "Give the home a name of 1 to 60 characters."; exit 1
  fi
  if [[ -n $camera_name ]]; then
    camera_dev=$(find_webcam)
    [[ -n $camera_dev ]] || {
      echo "No webcam found. Run this again without the webcam."; exit 1
    }
  fi
  if ((join)); then
    echo "This computer: $name. Its copy of the video in: $store.${camera_name:+ Webcam: $camera_name.}"
  else
    echo "Home: $name. Video in: $store.${camera_name:+ Webcam: $camera_name.}"
  fi
  http="${HTTP_ADDR:-0.0.0.0:8766}" https="${HTTPS_ADDR:-0.0.0.0:8767}"
  for p in "${http##*:}" "${https##*:}"; do
    if ss -ltn 2>/dev/null | grep ":$p\b" >/dev/null; then
      echo "Port $p is in use by another program. Pick others, like:"
      echo "  HTTP_ADDR=0.0.0.0:8866 HTTPS_ADDR=0.0.0.0:8867 $0"
      exit 1
    fi
  done
  if ((! auto && ! join)); then
    echo
    ask_password
  fi
fi

# --- the firewall: where ufw is on (Omarchy turns it on), other devices can't reach the home's
# page until its ports are open to this network
lan_net() {
  local dev
  dev=$(ip -4 route show default 2>/dev/null | awk '{print $5; exit}') || true
  [[ -n $dev ]] || return 0
  ip -4 route show scope link proto kernel dev "$dev" 2>/dev/null | awk '{print $1; exit}' || true
}
if have ufw && systemctl is-active -q ufw 2>/dev/null; then
  net=$(lan_net)
  if ((update)); then
    set -a
    [[ -f $ENV_FILE ]] && source "$ENV_FILE"
    set +a
    http="${HTTP_ADDR:-0.0.0.0:8766}" https="${HTTPS_ADDR:-0.0.0.0:8767}"
  fi
  rule="sudo ufw allow from ${net:-<this network>} to any port ${http##*:},${https##*:} proto tcp comment homecam"
  if ((! update)) && [[ -n $net ]]; then
    step "The firewall"
    echo "This computer's firewall (ufw) keeps phones and other computers away from the home's page."
    if ((auto)); then
      echo "To open it to this network only ($net), the person runs (it asks for their password):"
      echo "  $rule && sudo ufw allow from $net to any port 5353 proto udp comment homecam-discovery"
    elif [[ $(ask "Open ports ${http##*:} and ${https##*:} to this network only ($net)? It asks for your password (y/n)" "y") == [yY]* ]]; then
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
if ((! prebuilt)); then
  step "Building (a few minutes the first time)"
  "$ROOT/web/build.sh" >/dev/null
  # rust-toolchain.toml counts from this folder
  (
    cd "$ROOT"
    HOMECAM_WEB_DIR="$ROOT/web/dist" cargo build --release -p homecamd --bin homecamd --features embed-web
    if ((with_see)) || [[ -x target/release/homecamd-recognition ]]; then
      cargo build --release -p recognition
    fi
  )
  echo "Built."
fi

# --- 5. a new home: its settings, name and owner
if ((! update)); then
  if ((join)); then
    step "Looking for your home on this Wi-Fi"
    if [[ -x "$ROOT/target/release/homecamd" ]]; then
      mapfile -t homes < <("$ROOT/target/release/homecamd" computer find)
    else
      mapfile -t homes < <("$ROOT/target/release/homecamd-computer" find)
    fi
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
  ((join)) || "$ROOT/bin/homecamd" computer name "$name"
  if ((! auto && ! join)); then
    printf '%s\n' "$pw" | "$ROOT/bin/homecamd" computer password 2>/dev/null
    unset pw
    echo "Owner password set."
  fi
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
    for u in homecam-computer homecam-camera homecam-recaps homecam-tray; do
      if systemctl --user is-active -q "$u"; then systemctl --user restart "$u" && echo "Restarted $u."; fi
    done
    if ((desktop)) && [[ ! -e $UNIT_DIR/homecam-tray.service ]]; then
      add_units homecam-tray.service && pin_on_bar && echo "Added the sign on the bar (homecam-tray)."
    fi
  else
    # Install recaps as an hourly timer (0 MB idle RAM) instead of a resident daemon
    mkdir -p "$UNIT_DIR"
    rm -f "$UNIT_DIR/homecam-recaps-once.service"
    sed "s#%h/projects/homecam#$ROOT#g" "$ROOT/systemd/homecam-recaps-once.service" >"$UNIT_DIR/homecam-recaps-once.service"
    units=(homecam-computer.service homecam-recaps.timer)
    [[ -n $camera_name ]] && units+=(homecam-camera.service)
    ((desktop)) && units+=(homecam-tray.service)
    add_units "${units[@]}"
    ((desktop)) && pin_on_bar
  fi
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
fi

# --- 7. what to open
set -a
[[ -f $ENV_FILE ]] && source "$ENV_FILE"
set +a
ip=$(ip -4 route get 1.1.1.1 2>/dev/null | sed -n 's/.* src \([0-9.]*\).*/\1/p' || true)
addr="http://${ip:-$(hostname)}:${HTTP_ADDR##*:}/"
# a spare asks to join: the owner lets it in on the home's page, by the code this one shows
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
