#!/usr/bin/env bash
# Publishes into a throwaway repository and reads back what landed on gh-pages.
set -euo pipefail
script=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/publish-pages.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() { echo "FAIL  $1" >&2; exit 1; }
published() { git -C "$work/origin.git" show "gh-pages:$1"; }

git init -q --bare "$work/origin.git"
git init -q "$work/repo"
git -C "$work/repo" remote add origin "$work/origin.git"
mkdir "$work/files"
for f in code-walkthrough.html picture-it.html mbox-cleaner-demo.mp4 screens.png; do
    echo "first $f" >"$work/files/$f"
done
publish() { (cd "$work/repo" && GITHUB_REPOSITORY=o/r "$script" "$work/files" "$1" >/dev/null); }

publish 9
[ "$(published artifacts/pr-9/screens.png)" = "first screens.png" ] || fail "first publish"
published .nojekyll >/dev/null || fail ".nojekyll"
published artifacts/pr-9/index.html | grep -q 'preload="none"' || fail "video must not preload"

echo second >"$work/files/screens.png"
publish 10
[ "$(published artifacts/pr-9/screens.png)" = "first screens.png" ] || fail "earlier folder changed"
[ "$(published artifacts/pr-10/screens.png)" = second ] || fail "second publish"
order=$(published index.html | grep -o 'artifacts/pr-[0-9]*/' | tr '\n' ' ')
[ "$order" = "artifacts/pr-10/ artifacts/pr-9/ " ] || fail "index order: $order"
! published index.html | grep -q '<video' || fail "index must only link"

before=$(git -C "$work/origin.git" rev-parse gh-pages)
publish 10
[ "$(git -C "$work/origin.git" rev-parse gh-pages)" = "$before" ] || fail "rerun made a commit"

! publish '../x' 2>/dev/null || fail "accepted a bad PR number"
echo "PASS  publish-pages"
