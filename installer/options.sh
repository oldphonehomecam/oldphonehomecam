# What install.sh was asked to do.
# shellcheck shell=bash disable=SC2034,SC2154 # install.sh and its other parts set and read these too

parse_options() {
  while (($#)); do
    case $1 in
      --no-service) service=0 ;;
      --check) only=check ;;
      --join) join=1 ;;
      --with-see) with_see=1 ;;
      password) only=password ;;
      link) only=link ;;
      --name | --store | --webcam)
        [[ $# -ge 2 ]] || {
          echo "$1 needs a value"; exit 2
        }
        auto=1
        case $1 in --name) name=$2 ;; --store) store=$2 ;; --webcam) webcam=$2 ;; esac
        shift
        ;;
      -h | --help)
        sed -n '3,/^set -euo/{/^#/s/^# \{0,1\}//p}' "$0"; exit 0
        ;;
      *)
        echo "Unknown option: $1 (see --help)"; exit 2
        ;;
    esac
    shift
  done
  if [[ $webcam == [nN][oO] ]]; then webcam=""; fi # --webcam no
}
