#!/usr/bin/env bash
# Gathers a made-up change's evidence in a throwaway folder and reads back the result.
set -euo pipefail
script=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/pr-tab.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

fail() { echo "FAIL  $1" >&2; exit 1; }
run() { "$script" "$@" >/dev/null 2>&1; }

show=showcase/7-a-change
mkdir -p "$show" target
printf 'PASS  old-check\nPASS  mark-and-new-check\nPASS  new-check\n' >target/verify-result.txt

! run check 7-a-change || fail "accepted a missing page"
echo picture >"$show/picture-it.html"
echo diff >"$show/explain-diff.html"
! run check 7-a-change || fail "accepted neither a demo nor a reason"
echo 'Only workflow files changed.' >"$show/no-demo.txt"
run check 7-a-change || fail "rejected a complete folder"
! run check '../7-a-change' || fail "accepted a path outside showcase"

echo new-check >"$show/checks.txt"
run 7-a-change || fail "gather without a demo"
[ "$(cat target/pr-tab/explain-diff.html)" = diff ] || fail "explain-diff not gathered"
grep -qF 'Only workflow files changed.' target/pr-tab/demo.md || fail "reason not reported"
[ "$(grep -A3 '^## New in this PR' target/pr-tab/demo.md | grep -c PASS)" = 1 ] || fail "new checks"
[ ! -e target/pr-tab/screens.png ] || fail "made a screenshot with no demo"

rm "$show/no-demo.txt"
echo demo >"$show/demo.sh"
echo video >target/mbox-cleaner-demo.mp4
frames=target/verify/video-1/frames
mkdir -p "$frames"
n=0
for caption in one one two; do
    n=$((n + 1))
    ffmpeg -y -loglevel error -f lavfi -i "color=c=black:s=64x36" -frames:v 1 "$frames/00$n.png"
    printf '%s' "$caption" >"$frames/00$n.cap"
done
run 7-a-change || fail "gather with a demo"
[ -s target/pr-tab/screens.png ] && [ -s target/pr-tab/mbox-cleaner-demo.mp4 ] || fail "demo files"
size=$(ffprobe -v error -show_entries stream=width,height -of csv=p=0 target/pr-tab/screens.png)
[ "$size" = 1920,2160 ] || fail "one screen for each caption, got $size"
echo "PASS  pr-tab"
