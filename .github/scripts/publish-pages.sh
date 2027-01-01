#!/usr/bin/env bash
# Add one merged PR's files to the gh-pages site, keeping earlier PRs.
#   publish-pages.sh <folder of files> <pr number>   run inside the repository
set -euo pipefail
files=$(cd "$1" && pwd)
pr=$2
[[ $pr =~ ^[0-9]+$ ]] || { echo "not a PR number: $pr" >&2; exit 2; }
repo_url=https://github.com/${GITHUB_REPOSITORY:?}

site=$(mktemp -d)/site
trap 'git worktree remove --force "$site" 2>/dev/null || true' EXIT
# 2 means the branch is not there. Any other failure must not start an empty site.
found=0
git ls-remote --exit-code --heads origin gh-pages >/dev/null || found=$?
case $found in
0)
    git fetch -q --depth 1 origin gh-pages
    git worktree add -q --detach "$site" FETCH_HEAD
    ;;
2)
    git worktree add -q --orphan -b gh-pages "$site"
    ;;
*)
    echo "cannot reach origin" >&2
    exit "$found"
    ;;
esac
# The publish job checks out sparsely, and a new worktree inherits those rules.
git -C "$site" sparse-checkout disable

page=$site/artifacts/pr-$pr
rm -rf "$page"
mkdir -p "$page"
cp "$files"/{explain-diff.html,picture-it.html} "$page/"
for f in mbox-cleaner-demo.mp4 screens.png; do
    [ ! -f "$files/$f" ] || cp "$files/$f" "$page/"
done

head_of() {
    printf '<!doctype html>\n<meta charset="utf-8">\n'
    printf '<meta name="viewport" content="width=device-width, initial-scale=1">\n'
    printf '<title>%s</title>\n' "$1"
    printf '<style>body{font:16px sans-serif;max-width:60rem;margin:auto;padding:1rem}'
    printf 'img,video{max-width:100%%}</style>\n<h1>%s</h1>\n' "$1"
}

{
    head_of "mbox-cleaner PR #$pr"
    cat <<HTML
<p><a href="$repo_url/pull/$pr">The pull request</a> · <a href="../../">All merged PRs</a></p>
<ul>
<li><a href="explain-diff.html">What changed</a></li>
<li><a href="picture-it.html">Picture it</a></li>
</ul>
HTML
    if [ -f "$page/mbox-cleaner-demo.mp4" ]; then
        cat <<HTML
<h2>Video of the change, on made-up mail</h2>
<video controls preload="none" src="mbox-cleaner-demo.mp4"></video>
<h2>Screens</h2>
<img src="screens.png" alt="The last screen of each step in the demo">
HTML
    fi
} >"$page/index.html"

{
    head_of "mbox-cleaner: merged pull requests"
    echo '<ul>'
    for number in $(ls "$site/artifacts" | sed 's/^pr-//' | sort -rn); do
        echo "<li><a href=\"artifacts/pr-$number/\">PR #$number</a></li>"
    done
    echo '</ul>'
} >"$site/index.html"
# Serve the files as they are, without a Jekyll build.
touch "$site/.nojekyll"

git -C "$site" add -A
if git -C "$site" diff --cached --quiet; then
    echo "nothing changed"
else
    git -C "$site" -c user.name='github-actions[bot]' \
        -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
        commit -q -m "Publish PR #$pr"
    git -C "$site" push -q origin HEAD:refs/heads/gh-pages
    echo "published artifacts/pr-$pr/"
fi

# A push made with the workflow's token may not start a Pages build, so ask for one.
if ! answer=$(gh api -X POST "repos/$GITHUB_REPOSITORY/pages/builds" 2>&1); then
    grep -q 'HTTP 404' <<<"$answer" || { echo "$answer" >&2; exit 1; }
    echo "::warning::GitHub Pages is off: turn it on in Settings, Pages, branch gh-pages"
fi
