# Errors

Wrong input is explained and exits with a failure.

## Sub-features
- `not-mail`: importing a text file.
- `missing-db`: reporting on a database that does not exist.

## How to get to it (user POV)
- `mbox-cleaner import notes.txt`, `mbox-cleaner report absent.db`.

## Driving it with tmux
Preconditions: none.
- `09-not-mail.txt`: `is this an mbox file`, `exit: 1`.
- `10-missing-db.txt`: `not found`, and a non-zero exit.

## Gotchas
- A failed import keeps the previous database contents.
