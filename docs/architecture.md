# Architecture

```
src/
├── main.rs       command line; the only place the layers are wired
├── domain/       plain types and rules: no SQL, files or screen
│   ├── message.rs    Message, Summary, protected labels
│   └── cleanup.rs    views, suggestion rules, Gmail searches, sizes
├── app/          use cases any front end shares
│   ├── mod.rs        import, toggle a group, export
│   └── ports.rs      MailSource, MailStore, ExportSink
├── infra/        implements the ports
│   ├── mbox.rs       stream and parse the file
│   ├── sqlite.rs     schema and queries
│   └── export.rs     marked.csv and gmail-queries.txt
└── ui/
    ├── tui.rs        screen and keys
    └── report.rs     plain text summary
```

`domain` ← `app` ← `infra`, `ui`. Inner layers never name outer ones.

One deliberate shortcut: grouping and filtering run as SQL in `infra/sqlite.rs`, so
that large mailboxes are not loaded into memory to browse them. The domain says what
a selection or rule *is*; SQLite says how to find it.

## Changing things
- **New suggestion:** add a `Rule` in `domain/cleanup.rs` (with its title and place in
  `ALL`), then its condition in `rule_sql`.
- **New view:** add a `View` and a `Selection`, then handle both in `infra/sqlite.rs`.
- **A web front end:** put it beside `ui/`, call `app`, and wire it in its own binary.

## Guides
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- The skills in `.claude/skills/`
