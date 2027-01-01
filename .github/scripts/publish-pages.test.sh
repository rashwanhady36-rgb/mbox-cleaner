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
for f in explain-diff.html picture-it.html mbox-cleaner-demo.mp4 screens.png; do
    echo "first $f" >"$work/files/$f"
done
# Stands in for GitHub: notes each call, and fails with $work/gh-error if there is one.
mkdir "$work/bin"
cat >"$work/bin/gh" <<STUB
#!/usr/bin/env bash
echo "\$*" >>"$work/gh-calls"
[ ! -f "$work/gh-error" ] || { cat "$work/gh-error" >&2; exit 1; }
STUB
chmod +x "$work/bin/gh"
publish() { (cd "$work/repo" && PATH="$work/bin:$PATH" GITHUB_REPOSITORY=o/r "$script" "$work/files" "$1" >/dev/null); }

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

rm "$work/files/mbox-cleaner-demo.mp4" "$work/files/screens.png"
publish 14
published artifacts/pr-14/index.html | grep -q 'explain-diff.html' || fail "no link to the diff"
! published artifacts/pr-14/index.html | grep -qE '<video|<img' || fail "shows a demo there is none of"
echo video >"$work/files/mbox-cleaner-demo.mp4"
echo screens >"$work/files/screens.png"

# The publish job checks out only .github/scripts, and a new worktree inherits that.
git -C "$work/repo" sparse-checkout set .github/scripts
publish 11
[ "$(published artifacts/pr-11/screens.png)" = screens ] || fail "sparse checkout"

grep -qF 'api -X POST repos/o/r/pages/builds' "$work/gh-calls" || fail "no Pages build requested"
echo 'gh: Not Found (HTTP 404)' >"$work/gh-error"
publish 12 2>/dev/null || fail "Pages being off must not fail the run"
echo 'gh: Resource not accessible by integration (HTTP 403)' >"$work/gh-error"
! publish 13 2>/dev/null || fail "a refused build request must fail the run"
echo "PASS  publish-pages"
