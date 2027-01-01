#!/usr/bin/env bash
# Gather what shows this branch's change into target/pr-tab/.
#   pr-tab.sh check <branch>   is showcase/<branch>/ complete?
#   pr-tab.sh <branch>         gather it, with the video and screenshot if there is a demo
set -euo pipefail
only_check=
if [ "${1:-}" = check ]; then only_check=1; shift; fi
branch=${1:?usage: pr-tab.sh [check] <branch>}
dir=showcase/$branch

[[ $branch =~ ^[A-Za-z0-9][A-Za-z0-9._/-]*$ && $branch != *..* ]] ||
    { echo "not a branch name: $branch" >&2; exit 2; }
missing() { echo "missing: $1 (see AGENTS.md, Evidence for each PR)" >&2; exit 1; }
[ -s "$dir/picture-it.html" ] || missing "$dir/picture-it.html"
[ -s "$dir/explain-diff.html" ] || missing "$dir/explain-diff.html"
[ -s "$dir/demo.sh" ] || [ -s "$dir/no-demo.txt" ] || missing "$dir/demo.sh or $dir/no-demo.txt"
[ -z "$only_check" ] || exit 0

out=target/pr-tab
rm -rf "$out"
mkdir -p "$out"
cp "$dir/picture-it.html" "$dir/explain-diff.html" "$out/"

if [ -s "$dir/demo.sh" ]; then
    cp target/mbox-cleaner-demo.mp4 "$out/"
    frames=$(ls -d target/verify/video-*/frames | tail -1)
    # The last frame under each caption is that step's result. Keep the last four steps.
    shots=() seen=
    for cap in "$frames"/*.cap; do
        text=$(cat "$cap")
        if [ ${#shots[@]} -gt 0 ] && [ "$text" = "$seen" ]; then unset 'shots[-1]'; fi
        shots+=("${cap%.cap}.png")
        seen=$text
    done
    [ ${#shots[@]} -le 4 ] || shots=("${shots[@]: -4}")
    inputs=()
    for shot in "${shots[@]}"; do inputs+=(-i "$shot"); done
    stack=()
    [ ${#shots[@]} -eq 1 ] || stack=(-filter_complex "vstack=inputs=${#shots[@]},scale=1920:-1")
    ffmpeg -y -loglevel error "${inputs[@]}" "${stack[@]}" -frames:v 1 "$out/screens.png"
fi

{
    echo '# This change in the real program, on made-up mail'
    echo
    if [ -s "$dir/demo.sh" ]; then
        echo '![The last screen of each step in the demo](screens.png)'
    else
        echo "No video: $(cat "$dir/no-demo.txt")"
    fi
    echo
    if [ -s "$dir/checks.txt" ]; then
        echo '## New in this PR'
        echo '```'
        # The whole name: "export" must not pick up "mark-and-export".
        awk 'NR == FNR { new[$0] = 1; next }
             /^(PASS|FAIL)/ { name = $0; sub(/^(PASS|FAIL) +/, "", name); if (name in new) print }' \
            "$dir/checks.txt" target/verify-result.txt
        echo '```'
    fi
    echo '## All checks in the real program'
    echo '```'
    grep -E '^(PASS|FAIL)' target/verify-result.txt
    echo '```'
    if [ -s "$dir/demo.sh" ]; then
        echo 'Not tested: a real Takeout export, and the searches in a real Gmail account.'
        echo
        echo '## Video'
    fi
} >"$out/demo.md"
