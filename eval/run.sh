#!/usr/bin/env bash
# Evaluate motionbox on the kitchen gold set (eval/gold-kitchen.csv) and on light-change clips
# generated from the same footage. Prints the scores; exit status 1 if anything regressed.
#   usage: eval/run.sh [--homecamd] [recordings dir]      (default ~/Videos/homecam/kitchen)
#   --homecamd: evaluate homecamd's live analysis path (replay mode) instead of motionbox
# Needs cargo and a full ffmpeg on PATH (to make the clips). About 6 minutes, ~14 processes.
# The gold set and the clip sources are specific to the kitchen recordings of Dec 2026.
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
tool=motionbox; [[ ${1:-} == --homecamd ]] && { tool=homecamd; shift; }
REC=${1:-$HOME/Videos/homecam/kitchen}
cargo build --release -q --manifest-path "$ROOT/Cargo.toml"
BIN="$ROOT/target/release"
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT

analyze_range() {  # from to out
  if [[ $tool == motionbox ]]; then "$BIN/motionbox" --ignore .live. --from "$1" --to "$2" "$REC" "$3" 2>/dev/null
  else "$BIN/homecamd" replay --from "$1" --to "$2" "$REC" "$3" 2>/dev/null; fi
}
analyze_clip() {  # file out   (homecamd takes the time from the name, so give the clip a dated one)
  if [[ $tool == motionbox ]]; then "$BIN/motionbox" "$1" "$2" 2>/dev/null
  else local d; d=$(mktemp -d -p "$work"); ln -s "$1" "$d/2030-01-01_00-00-00.mp4"; "$BIN/homecamd" replay "$d" "$2" 2>/dev/null; fi
}

# 1) real footage: all of Dec 6 (visits) in 4 parallel chunks, and Dec 8 daytime (sunlight)
for r in "2026-12-06 2026-12-06_06" "2026-12-06_06 2026-12-06_12" "2026-12-06_12 2026-12-06_18" \
         "2026-12-06_18 2026-12-07" "2026-12-08_09 2026-12-08_18"; do
  set -- $r; analyze_range "$1" "$2" "$work/real" &
done

# 2) light changes on 5 empty minutes (geq must clip at 255: without min() it wraps white to black) (want no periods), and a cat under two light steps (want one)
quiet="$REC/2026-12-06_14-18-21.mp4" cat="$REC/2026-12-06_10-08-21.mp4"
clip() {  # name source filter
  ffmpeg -v error -nostdin -y -t 300 -i "$2" -vf "$3" -c:v libx264 -preset veryfast -crf 26 -g 100 -an "$work/clips/$1.mp4"
  analyze_clip "$work/clips/$1.mp4" "$work/out/$1"
}
mkdir -p "$work/clips" "$work/out"
clip control           "$quiet" "null" &
clip lamp_on_x1.8      "$quiet" "lutyuv=y=val*1.8:enable='gte(t,120)'" &
clip lamp_off_x0.35    "$quiet" "lutyuv=y=val*0.35:enable='gte(t,120)'" &
clip sunset_fade       "$quiet" "eq=eval=frame:contrast='1-0.7*t/300':brightness='-0.25*t/300'" &
clip uneven_lamp       "$quiet" "geq=lum='min(255,lum(X,Y)*(0.3+1.4*X/W))':cb='cb(X,Y)':cr='cr(X,Y)':enable='gte(t,120)'" &
clip night_mode        "$quiet" "hue=s=0:enable='gte(t,120)',eq=contrast=1.5:brightness=0.08:enable='gte(t,120)'" &
clip exposure_pumping  "$quiet" "eq=eval=frame:brightness='0.12*sin(2*PI*t/7)'" &
clip blinking_30s      "$quiet" "lutyuv=y=val*0.4:enable='lt(mod(t,60),30)'" &
clip cat_light_steps   "$cat"   "lutyuv=y=val*1.8:enable='between(t,15,50)',lutyuv=y=val*0.4:enable='gte(t,90)'" &
wait

none=()
for d in "$work"/out/*; do [[ ${d##*/} == cat_* ]] || none+=(--none "$d"); done
# baseline 2026-12-09: 27 of 29; the two misses are a cat sitting almost still at the water bowl
echo "== $tool"
"$BIN/motionbox-eval" "$ROOT/eval/gold-kitchen.csv" "$work/real" --min-visits 27 "${none[@]}" --some "$work/out/cat_light_steps"
