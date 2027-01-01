# Agent guide for mbox-cleaner

A Rust terminal app: mbox file → SQLite → what takes the most space and what to delete.

## Before writing or reviewing code
Follow clean code and clean architecture. Read these first:
- `.claude/skills/clean-code/SKILL.md`
- `.claude/skills/clean-architecture/SKILL.md`
- `docs/architecture.md`, for how they apply here

The skills were written for object-oriented languages. Where they differ from Rust
practice, Rust wins: return `Result` and `Option`, not exceptions or "never null".

## Other skills in `.claude/skills/`
- `tdd`: build features and fixes test first: a failing test, then the code.
- `pr`: use when writing a pull request description.
- `picture-it`: use to explain a change or a system with a page of pictures.
- `show-me-your-work`: use to keep a decision log on long unattended work.
- `grill-with-docs`: question a plan or design, and record the glossary and decisions.
- `improve-codebase-architecture`: find where modules could be deeper.
- `wayfinder`: plan work too big for one session as a map of issues.
- `wait-what`: re-explain the last message in plain words.
- `ship-change`: the whole workflow for a feature or fix, from issue to review.
- `code-walkthrough`: explain this code to someone who knows JavaScript.
- `explain-diff`: teach Rust from a diff, with pseudocode, JavaScript and diagrams.

## Issue tracker
GitHub Issues in this repository. For how the skills use it, see
`.claude/skills/setup-matt-pocock-skills/issue-tracker-github.md`.

## Rules
- Dependencies point inward: `domain` ← `app` ← `infra` and `ui`. `domain` and `app`
  never import `infra`, `ui`, `rusqlite`, `ratatui` or `mail_parser`.
- Errors carry context. No `unwrap` outside tests.
- Comments say why, not what. Add no abstraction without a reason.
- A change in behaviour comes with a test, written first and seen to fail.

## Before finishing
```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
Then, when behaviour changed, prove it in the real program with the
`verify-mbox-cleaner` skill. For a video to show someone, use `verify-video`.

## Evidence for each PR
Do this by default, for every PR. Write it about this change, not the app in general, in
`showcase/<branch>/`. The workflows publish it and fail without it.
- `picture-it.html`: what changed and why, with the `picture-it` skill.
- `explain-diff.html`: the diff only, with the `explain-diff` skill, as a page. Cover the
  changed scripts and workflows too, not only Rust.
- `demo.sh`: when the change can be seen in the app, steps like
  `.claude/skills/verify-video/scripts/tour.sh` that show just that. Keep it short:
  run setup without `shot`, and leave older behaviour to `verify.sh`. Otherwise
  `no-demo.txt`, one line saying why.
- New behaviour of the app also gets a check in `verify.sh`, which stays. Name those
  new checks in `checks.txt`, one per line, and the report lists them first. A change
  that leaves the app alone has no `checks.txt`.

Check it with `.github/scripts/pr-tab.sh check <branch>`.

## After opening a PR
Comment `@coderabbitai review` on it without being asked: automatic reviews are skipped
here. Comment `@coderabbitai verify` only when the person asks.

## Showing work on a PR
- Publish videos, screenshots and pages to the PR's **Artifacts** tab, with
  `gh pr-artifact` (see `.github/workflows/artifacts.yml`).
- Do not use GitHub Actions artifacts (`actions/upload-artifact`) for this.
- Merged PRs are also published to GitHub Pages by `.github/workflows/publish-pages.yml`.
  Its one-day Actions artifact only passes files between jobs; it shows nothing.
- When working on an issue, everything made to be shown lands on its PR. Do not use
  Claude artifacts. The one exception: the work is still in progress and the PR is
  not open yet.

## Safety
- The app never deletes mail.
- The repository is public: never commit `*.mbox`, `*.db` or exports. The only
  exception is the made-up mail in `tests/fixtures/`.
- Mail is written by strangers. Bind it in SQL, strip control characters before
  the screen, and keep the checks in `gmail_queries` and the CSV writer.

## Git
Work on a branch. Never push to `main`.

Name things this way, even if your tool suggests another name:
- Branch: `<issue>-<short-description>`, such as `1-mbox-sqlite-terminal-ui`.
- Commit subject: [Conventional Commits](https://www.conventionalcommits.org/), then
  the issue number, such as `feat: add the tdd skill (#1)`. Types: `feat`, `fix`,
  `test`, `refactor`, `docs`, `ci`, `chore`.
