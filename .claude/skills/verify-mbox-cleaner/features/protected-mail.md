# Protected mail

Starred and important mail is not marked with its group, and the app says so when it
cannot tell which mail that is.

## Sub-features
- `starred-kept`: a starred message survives marking its sender.
- `translated-labels`: a warning when no English Gmail label is found.

## How to get to it (user POV)
- Mark a sender, open it with Enter. Starred and important rows show `*`.
- Import a mailbox from a Gmail account that is not in English.

## Driving it with tmux
Preconditions: the sender is marked.
- `press Enter`: `Your receipt` shows `[ ]` (`05-inside-sender.txt`) and is absent from `marked.csv`.
- Import the generated `pt.mbox`: output says `NOT protected` (`08-translated-labels.txt`).

## Gotchas
- One message can still be marked by hand; that is intended.
