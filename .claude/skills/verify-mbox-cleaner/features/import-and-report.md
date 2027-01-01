# Import and report

Read an mbox into a database and print what takes the most space.

## Sub-features
- `import`: says how many messages were read.
- `report`: totals, suggestions, senders, years.

## How to get to it (user POV)
- `mbox-cleaner import <file.mbox> [mail.db]`, then `mbox-cleaner report [mail.db]`.

## Driving it with tmux
Preconditions: none beyond the baseline.
- `verify.sh run` writes `01-import.txt` (`Imported 4 messages`, `exit: 0`) and
  `02-report.txt` (`4 messages`, `news@shop.example`).

## Gotchas
- Progress uses carriage returns, so the evidence turns them into lines.
