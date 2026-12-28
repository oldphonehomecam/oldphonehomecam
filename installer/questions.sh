# A new home: the questions (the password is kept for after the build).
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

# what the webcam program reads: a Raspberry Pi's own camera (its /dev/video* don't give pictures),
# else the first webcam; nothing when there is none
find_webcam() {
  if have rpicam-hello && rpicam-hello --list-cameras 2>&1 | grep '^0 : ' >/dev/null; then
    echo rpicam
  elif [[ -e /dev/video0 ]]; then
    echo /dev/video0
  fi
}

ask_about_home() {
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
}
