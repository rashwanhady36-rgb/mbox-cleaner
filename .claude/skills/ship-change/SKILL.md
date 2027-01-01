---
name: ship-change
description: "The workflow for a change in this repository: issue, branch, build, check, prove, review, show. Use when starting or finishing a feature or fix."
---

# Ship a change

1. **Track it.** Find or open a GitHub issue.
2. **Branch.** Never work on `main`.
3. **Build it test first** with [`tdd`](../tdd/SKILL.md): test [behaviour, not implementation](../tdd/this-repo.md), agree where to test, write one test, run it and see it
   fail, write just enough to pass, repeat. Follow [`clean-code`](../clean-code/SKILL.md) and [`clean-architecture`](../clean-architecture/SKILL.md).
4. **Check:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
5. **Prove it** in the real program with [`verify-mbox-cleaner`](../verify-mbox-cleaner/SKILL.md).
6. **Write the evidence** in `showcase/<branch>/`: see AGENTS.md, Evidence for each PR.
7. **Open a PR** when the person asks, with its body written by [`pr`](../pr/SKILL.md).
8. **Review.** Comment `@coderabbitai review` on the PR. Automatic reviews are skipped on
   this repository, so ask each time. Add `@coderabbitai verify`, which runs the app, only
   when the person asks.
   Check each finding against the code, fix what is real, and reply on what is not.
9. **Show it,** as the person asks: [`verify-video`](../verify-video/SKILL.md) for a video, [`picture-it`](../picture-it/SKILL.md) for pictures.

On a PR, `.github/workflows/artifacts.yml` publishes that folder, the checks and the demo
video to the PR's Artifacts tab. Never use GitHub Actions artifacts to show work.
After a merge, `.github/workflows/publish-pages.yml` keeps a permanent copy at
`https://rashwanhady36-rgb.github.io/mbox-cleaner/artifacts/pr-<number>/`.
Do not use Claude artifacts either, unless the work is in progress and the PR is not open yet. `docs/picture-it.html` is a hand-made snapshot.

Report what was not tested. Merging is the person's call.

## Learning (optional)
Run these for yourself only when the person asks: they cost more the more they cover.
- [`explain-diff`](../explain-diff/SKILL.md) for a commit or part they name. The page for a
  PR is not optional.
- [`code-walkthrough`](../code-walkthrough/SKILL.md): the whole codebase. It is no longer
  published with each PR.
