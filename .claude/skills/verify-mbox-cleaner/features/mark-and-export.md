# Mark and export

Mark a sender's mail on the screen and write the files used to delete it in Gmail.

## Sub-features
- `mark`: Space marks a whole group.
- `export`: `e` writes `marked.csv` and `gmail-queries.txt`.

## How to get to it (user POV)
- `mbox-cleaner tui`, press `2` for Senders, Space, `e`, `q`.

## Driving it with tmux
Preconditions: the sample is imported.
- `press 2`, `press Space`: footer says `Marked: 2 messages` (`04-sender-marked.txt`).
- `press e`: footer says `Exported 2 messages` (`06-exported.txt`).
- `marked.csv` holds the two newsletters; `gmail-queries.txt` is one `from:` search.
- `07-database.txt`: exactly two rows are marked.

## Gotchas
- Space acts on the selected row. The script relies on `news@shop.example` being the
  biggest sender in the sample.
