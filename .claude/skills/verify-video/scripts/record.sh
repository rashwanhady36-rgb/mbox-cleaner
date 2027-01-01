#!/usr/bin/env bash
# Record a real session as a video. Every frame is what the terminal showed.
#   record.sh [steps]   prints the path of the mp4; steps default to tour.sh
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd "$here/../../../.." && pwd)
scenario=$(realpath -e "${1:-$here/tour.sh}")
for tool in cargo tmux node ffmpeg; do
    command -v "$tool" >/dev/null || { echo "missing: $tool" >&2; exit 1; }
done
node -e "require('playwright')" 2>/dev/null || { echo "missing: node package playwright" >&2; exit 1; }
(cd "$repo" && cargo build --release --quiet)

run=$(date +%Y%m%d-%H%M%S)-$$
evidence=$repo/target/verify/video-$run
out=$evidence/frames
mkdir -p "$out"
work=$(mktemp -d)
socket=video-$run
trap 'tmux -L "$socket" kill-server 2>/dev/null || true; rm -rf "$work"' EXIT
cp "$repo/tests/fixtures/sample.mbox" "$work/"
cp "$repo/target/release/mbox-cleaner" "$work/"
cd "$work"
printf 'PS1="$ "\nPATH="%s:$PATH"\n' "$work" > rc
tmux -L "$socket" -f /dev/null new-session -d -s v -x 100 -y 22 "bash --rcfile $work/rc -i"
n=0
shot() { n=$((n+1)); f=$(printf '%s/%03d' "$out" "$n"); tmux -L "$socket" capture-pane -e -p -t v >"$f.ansi"; printf '%s' "$1" >"$f.cap"; echo "$2" >"$f.sec"; }
see() { for _ in $(seq 100); do tmux -L "$socket" capture-pane -p -t v | grep -qF -- "$1" && return; sleep 0.1; done; echo "never saw $1"; tmux -L "$socket" capture-pane -p -t v; exit 1; }
key() { tmux -L "$socket" send-keys -t v "$@"; sleep 0.4; }
type_cmd() { # caption, command
    local cap=$1 cmd=$2 i
    for ((i=4; i<${#cmd}; i+=4)); do tmux -L "$socket" send-keys -t v -l -- "${cmd:i-4:4}"; sleep 0.05; shot "$cap" 0.12; done
    tmux -L "$socket" send-keys -t v -l -- "${cmd:i-4}"; sleep 0.2; shot "$cap" 0.8
}
# shellcheck source=tour.sh
. "$scenario"
tmux -L "$socket" kill-server 2>/dev/null || true
cd "$evidence"
node "$here/render.js"
ffmpeg -y -loglevel error -f concat -safe 0 -i list.txt -vf "fps=25,format=yuv420p" \
    -c:v libx264 -crf 22 -movflags +faststart demo.mp4
echo "video: ${evidence#"$repo"/}/demo.mp4"
