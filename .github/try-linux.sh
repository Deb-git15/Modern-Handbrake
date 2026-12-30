#!/bin/bash
# Opens a folder with subfolders in the app and converts it to AV1.
#   try-linux.sh          the installed package, on a virtual display; run as root on a computer that can be thrown away
#   try-linux.sh IMAGE    the container for CasaOS
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd) work=$(mktemp -d) image=${1:-}
app=/usr/lib/handbrake-modern
videos=$work/videos config=$work/config
mkdir -p "$videos/day 1" "$config"
make() { ffmpeg -v error -f lavfi -i testsrc2=s=640x360:d=4 -f lavfi -i sine=d=4 -c:v libx264 -pix_fmt yuv420p -c:a aac "$@"; }
make -ac 1 "$videos/a mono.mp4"
make -ac 2 "$videos/day 1/Žluťoučký kůň.mkv"

if [ "$image" ]; then
  docker run --rm --entrypoint cat "$image" $app/en.js | cat - "$here/try-linux.js" > "$work/en.js"
  chmod 644 "$work/en.js"
  docker run -d --name trial -p 5800:5800 --shm-size 512m -e USER_ID="$(id -u)" -e GROUP_ID="$(id -g)" \
    -v "$config:/config" -v "$videos:/videos" -v "$work/en.js:$app/en.js:ro" "$image" >/dev/null
  trap 'docker logs trial 2>&1 | tail -40; docker rm -f trial >/dev/null' EXIT
  for i in $(seq 60); do docker exec trial pgrep -f WebKitWebProcess >/dev/null && break; sleep 1; done
  curl -fsS -o /dev/null http://localhost:5800/ && echo 'OK   the page of the container opens'
  docker exec -u "$(id -u):$(id -g)" -e HOME=/config -e XDG_RUNTIME_DIR=/tmp/run-app -e DISPLAY=:0 trial handbrake-modern /videos
  log=$config/xdg/data/HandBrakeModern/log.txt
  copy="$videos/videos AV1-30" # a volume has nothing next to it
else
  cat "$here/try-linux.js" >> $app/en.js
  export HOME=$work/home XDG_RUNTIME_DIR=$work/run GTK_USE_PORTAL=0 LIBGL_ALWAYS_SOFTWARE=1
  mkdir -p -m 700 "$HOME" "$XDG_RUNTIME_DIR"
  xvfb-run -a dbus-run-session handbrake-modern "$videos" >"$work/err.txt" 2>&1 &
  app_pid=$!
  trap 'tail -5 "$work/err.txt"; kill $app_pid 2>/dev/null || true' EXIT
  log=$HOME/.local/share/HandBrakeModern/log.txt
  copy="$videos AV1-30"
fi

for i in $(seq 90); do grep -qs TRIAL "$log" && break; sleep 1; done
cat "$log" || true
if [ "$image" ]; then # what the user sees in the browser
  node "$here/shot.mjs" http://localhost:5800/ shot-casaos.png || true
fi
bad=0
check() { if [ "$2" = "$3" ]; then echo "OK   $1"; else echo "FAIL $1: $2, expected $3"; bad=1; fi; }
probe() { ffprobe -v error -show_entries "$1" -of csv=p=0 "$2" | paste -sd ' '; }
for f in "a mono:1" "day 1/Žluťoučký kůň:2"; do
  out="$copy/${f%:*}.mp4"
  check "$out" "$(probe stream=codec_name "$out")" 'av1 aac'
  check '  channels' "$(ffprobe -v error -select_streams a -show_entries stream=channels -of csv=p=0 "$out")" "${f#*:}"
  check '  comment' "$(probe format_tags=comment "$out" | tr -d '"')" 'HandBrake Modern, AV1 (SVT-AV1), RF 30, preset 10'
  check '  owner' "$(stat -c %u "$out")" "$(id -u)"
done
check 'preview picture' "$(grep -o '"picture":[0-9]*' "$log")" '"picture":640'
check 'nothing unfinished left' "$(find "$videos" "$copy" -name '*.cast*' | wc -l)" 0
if [ ! "$image" ]; then
  handbrake-modern --quit
  for i in $(seq 10); do kill -0 $app_pid 2>/dev/null || break; sleep 1; done
  check 'quits when asked' "$(kill -0 $app_pid 2>/dev/null && echo runs || echo ended)" ended
  check 'temporary folder removed' "$(find "${TMPDIR:-/tmp}/HandBrakeModern-$(id -u)" -mindepth 1 | wc -l)" 0
fi
exit $bad
