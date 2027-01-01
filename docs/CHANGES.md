# What changed: the first version of mbox-cleaner

Tracked in [issue #1](https://github.com/rashwanhady36-rgb/mbox-cleaner/issues/1).
Branch `1-mbox-sqlite-terminal-ui`, not merged into `main`.

## In one sentence
It reads your mail export into SQLite, shows what takes the most space, and writes Gmail
searches so that you can delete it yourself. The app never deletes mail.

## Picture it
Think of it as **sorting a packed storage room with a clipboard**.

| In the picture | In the app |
|---|---|
| The sealed moving crate | the `.mbox` file |
| The clerk unpacking one box at a time | `infra/mbox.rs` |
| The card index | SQLite (`mail.db`) |
| Shelves sorted by weight and owner | views: senders, years, largest |
| A red sticker | marking a message |
| A "keep" tag | Starred and Important |
| The note you hand to the movers | `gmail-queries.txt` |

**Where the picture misleads:** the stickers are on a copy. Nothing leaves your mailbox
until you run the searches in Gmail yourself.

### Step 1: read
```mermaid
flowchart LR
    A[mbox file] --> B[(mail.db)]
```

### Step 2: browse and mark
```mermaid
flowchart LR
    A[mbox file] --> B[(mail.db)]
    B --> C[report]
    B <--> D[terminal UI]
```

### Step 3: export, then you delete
```mermaid
flowchart LR
    A[mbox file] --> B[(mail.db)]
    B --> C[report]
    B <--> D[terminal UI]
    D --> E[gmail-queries.txt]
    D --> F[marked.csv]
    E -. you paste it .-> G[Gmail]
```

### How the code is layered
Arrows mean "depends on".
```mermaid
flowchart LR
    ui --> app
    infra --> app
    app --> domain
    ui --> domain
    infra --> domain
    main --> ui
    main --> infra
```

### Picture prompt
No image tool was available, so no image was made. Paste this into one:

> A whimsical illustration of a tidy clerk in a crowded storage room, unpacking one box at
> a time from a large sealed crate, writing cards into a wooden card index, and placing red
> stickers on the heaviest boxes. A few boxes wear green "KEEP" tags. By the door, a single
> handwritten note waits for the movers. Short labels only: "crate", "index", "keep".

## Files
| File | What it does |
|---|---|
| `src/domain/message.rs` | message types, protected labels |
| `src/domain/cleanup.rs` | views, suggestion rules, Gmail searches, sizes |
| `src/app/mod.rs`, `ports.rs` | import, mark a group, export; the interfaces they need |
| `src/infra/mbox.rs` | streams and parses the mbox |
| `src/infra/sqlite.rs` | schema and queries |
| `src/infra/export.rs` | writes the CSV and the searches |
| `src/ui/tui.rs`, `report.rs` | terminal screen and text summary |
| `src/main.rs`, `lib.rs` | command line and wiring |
| `tests/` | integration and end-to-end tests, made-up mail |
| `AGENTS.md`, `CLAUDE.md`, `.claude/skills/` | rules and skills for coding agents |
| `README.md`, `docs/architecture.md` | how to use it and how it is built |

## Checks
13 tests pass (5 unit, 4 integration, 4 end-to-end). Formatting and lint checks are clean.

## Not checked yet
- The Gmail searches on a real account ([#2](https://github.com/rashwanhady36-rgb/mbox-cleaner/issues/2))
- A real Takeout export ([#3](https://github.com/rashwanhady36-rgb/mbox-cleaner/issues/3))
