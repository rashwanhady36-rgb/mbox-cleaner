---
name: verify-mbox-cleaner
description: "Prove mbox-cleaner works by driving the built program in a real terminal: import, report, the tui screen, export. Use after changing behaviour, or when asked to show that it works."
---

# Verify mbox-cleaner

A command-line and terminal-screen app with no server. `cargo test` checks the code;
this drives the release build as a user would and keeps what it showed.

All commands run from the repository root. Needs `cargo`, `tmux` and `python3`.

## Launch
```
cargo build --release
```
Ready when `doctor` says `ok`. Each run works in its own temporary folder with its own
tmux server, so runs can go side by side and never touch your `mail.db`.

## Doctor
```
.claude/skills/verify-mbox-cleaner/scripts/verify.sh doctor
```
Read-only. Fails if a tool or the sample mail is missing, or the build is older than the code.

## Drive
```
.claude/skills/verify-mbox-cleaner/scripts/verify.sh run
```
Builds, runs every journey in [features/](features/README.md), and stops at the first `FAIL`.
A new journey goes in the script and in the feature map together.

## Evidence
Each run writes `target/verify/<date-time-pid>/`: `result.txt`, each command with its
output and exit code, each screen as text, the two export files and the database rows.
Report the folder and the `result.txt` lines. `cargo clean` removes it.

Proof means keys pressed in the real program, then both the screen and the files or
database it changed. Use only the made-up mail: evidence repeats senders and subjects,
so never run this on real mail and never commit `target/`.

Not covered, and not to be claimed: a real Google Takeout file, and what Gmail does
with the searches (issues #2 and #3).

## Cleanup
Automatic: the script kills only its own tmux server and removes its temporary folder,
on success or failure. Evidence stays.
