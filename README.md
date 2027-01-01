# mbox-cleaner

Find out which emails take the most storage, and what is safest to delete.
Everything runs on your computer. **The app never deletes mail.**

## Get your mail
Gmail: [Google Takeout](https://takeout.google.com) → select only **Mail** → download and unzip.

## Use
```
cargo run --release -- import path/to/All\ mail.mbox   # creates mail.db
cargo run --release -- report                          # quick summary
cargo run --release -- tui                             # browse, mark, export
```

| Key | Action |
|-----|--------|
| `1`-`6`, `Tab` | Suggestions, Senders, Domains, Years, Labels, Largest |
| `Enter` / `Esc` | open a group / go back |
| `Space` | mark a message or a whole group |
| `e` | export |
| `q` | quit |

## Delete what you marked
**First turn off conversation view in Gmail** (Settings, General). With it on, a search
can show a whole conversation, and deleting it also deletes messages you did not mark,
including starred ones and newer replies.

Export writes two files next to the database:
- `gmail-queries.txt`: paste each line into Gmail's search box, check the results,
  select all, delete. Then empty the Trash to free the space.
- `marked.csv`: the list of marked messages.

You can also query the database yourself:
```
sqlite3 mail.db "SELECT sender, sum(size)/1000000 AS mb FROM messages GROUP BY 1 ORDER BY 2 DESC LIMIT 20"
```

## Good to know
- Starred and Important mail is left out of suggestions and group marking. You can
  still mark one message by hand.
- **Check every Gmail search before deleting.** They have not been tried on a real
  account. `from:` can also match mail that was not in your mbox.
- Gmail searches skip Spam and Trash: empty those two folders in Gmail directly.
- Importing again replaces the database, including your marks.
- Lists show the 2000 biggest rows.
- Suggestions and protection rely on Gmail's English label names. If an import finds
  none, the app warns that starred and important mail is not protected.
- A `from:` search stops at the newest message date that is not later than the mbox
  file's own date. Without one, messages are searched by ID.
- `mail.db` holds your senders and subjects. Keep it private.

## Develop
See [AGENTS.md](AGENTS.md) and [docs/architecture.md](docs/architecture.md). `cargo test`
includes end-to-end tests that drive the built program in a pseudo-terminal.
