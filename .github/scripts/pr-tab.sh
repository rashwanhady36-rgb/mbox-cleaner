#!/usr/bin/env bash
# Gather the pages, the video and one picture of the main screens into target/pr-tab/.
set -euo pipefail
out=target/pr-tab
mkdir -p "$out"
cp target/mbox-cleaner-demo.mp4 target/code-walkthrough.html docs/picture-it.html "$out/"

frames=$(ls -d target/verify/video-*/frames | tail -1)
frame() { # the screenshot under the caption that starts with $1
    local cap
    cap=$(grep -l "^$1" "$frames"/*.cap | tail -1)
    echo "${cap%.cap}.png"
}
ffmpeg -y -loglevel error -i "$(frame '4 messages')" -i "$(frame 'A summary')" \
    -i "$(frame 'Press Enter')" -i "$(frame 'You run this')" \
    -filter_complex 'xstack=inputs=4:layout=0_0|w0_0|0_h0|w0_h0,scale=1920:-1' \
    -frames:v 1 "$out/screens.png"

{
    echo '# The app working, on made-up mail'
    echo
    echo '![Import, summary, marked list and Gmail search](screens.png)'
    echo
    echo '## Checks in the real program'
    echo '```'
    grep -E '^(PASS|FAIL)' target/verify-result.txt
    echo '```'
    echo 'Not tested: a real Takeout export, and the searches in a real Gmail account.'
    echo
    echo '## Video'
} >"$out/demo.md"
