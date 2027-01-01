#!/usr/bin/env bash
# Record a real session as a video. Every frame is what the terminal showed.
#   record.sh   prints the path of the mp4
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd "$here/../../../.." && pwd)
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
see '$'
type_cmd "1. Read the mail file (made-up sample mail)" "mbox-cleaner import sample.mbox"
key Enter; see "Imported 4"; shot "4 messages are now in a database" 2.5
key -l "clear"; key Enter; sleep 0.3
type_cmd "2. What takes the most space?" "mbox-cleaner report"
key Enter; see "Years"; see "2019"; shot "A summary: by suggestion, sender and year" 5
key -l "clear"; key Enter; sleep 0.3
type_cmd "3. Open the screen" "mbox-cleaner tui"
key Enter; see "Newsletters and mailing lists"; shot "Suggestions: the safest things to delete first" 3.5
key 2; see "news@shop.example"; shot "Press 2: senders, biggest first" 3
key Space; see "Marked: 2 messages"; shot "Press Space: marks 2 of the shop's 3 messages" 3.5
key Enter; see "Your receipt"; shot "Press Enter: the starred receipt (*) was NOT marked" 5
key BSpace; see "Messages Group"; shot "Back" 1.2
key 6; see "Invoice"; shot "Press 6: the largest messages" 3
key 2; see "Messages Group"; key e; see "Exported 2"; shot "Press e: writes the files. Nothing is deleted." 4
key q; sleep 0.5; key -l "clear"; key Enter; sleep 0.3
type_cmd "4. The Gmail search you paste yourself" "cat gmail-queries.txt"
key Enter; see "before:2019"; shot "You run this in Gmail and check the results" 4.5
type_cmd "And the list of what you marked" "cat marked.csv"
key Enter; see "Weekend deals"; shot "Done. Import, see, mark, export." 5
tmux -L "$socket" kill-server 2>/dev/null || true
cd "$evidence"
node "$here/render.js"
ffmpeg -y -loglevel error -f concat -safe 0 -i list.txt -vf "fps=25,format=yuv420p" \
    -c:v libx264 -crf 22 -movflags +faststart demo.mp4
echo "video: ${evidence#"$repo"/}/demo.mp4"
