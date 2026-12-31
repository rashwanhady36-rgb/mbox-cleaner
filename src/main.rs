//! Command line. The only place the layers are wired together.
use anyhow::{Result, bail};
use mbox_cleaner::app;
use mbox_cleaner::app::ports::MailStore;
use mbox_cleaner::domain::cleanup::human_size;
use mbox_cleaner::infra::export::ExportFolder;
use mbox_cleaner::infra::mbox::MboxFile;
use mbox_cleaner::infra::sqlite::SqliteStore;
use mbox_cleaner::ui;
use std::path::{Path, PathBuf};

const DEFAULT_DB: &str = "mail.db";
const USAGE: &str = "usage:
  mbox-cleaner import <file.mbox> [mail.db]   read an mbox into SQLite
  mbox-cleaner report [mail.db]               print what takes the most space
  mbox-cleaner tui    [mail.db]               browse, mark and export";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["import", mbox] => import(mbox, DEFAULT_DB),
        ["import", mbox, db] => import(mbox, db),
        ["report"] => report(DEFAULT_DB),
        ["report", db] => report(db),
        ["tui"] => browse(DEFAULT_DB),
        ["tui", db] => browse(db),
        _ => bail!("{USAGE}"),
    }
}

fn import(mbox: &str, db: &str) -> Result<()> {
    // Open the mailbox first, so that a wrong path leaves no empty database.
    let mut source = MboxFile::open(Path::new(mbox))?;
    let mut store = SqliteStore::create(Path::new(db))?;
    let count = app::import(&mut source, &mut store, &mut |read, total| {
        eprint!("\r{} of {}", human_size(read), human_size(total));
    })?;
    eprintln!("\rImported {count} messages into {db}");
    if store.totals()?.protection_unknown {
        eprintln!("{}", ui::UNPROTECTED_WARNING);
    }
    Ok(())
}

fn report(db: &str) -> Result<()> {
    let store = SqliteStore::open(Path::new(db))?;
    match ui::report::print(&store, &mut std::io::stdout().lock()) {
        // The reader, such as `head`, has seen enough.
        Err(error) if is_broken_pipe(&error) => Ok(()),
        result => result,
    }
}

fn is_broken_pipe(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<std::io::Error>()
        .is_some_and(|e| e.kind() == std::io::ErrorKind::BrokenPipe)
}

fn browse(db: &str) -> Result<()> {
    let name = Path::new(db).file_name().and_then(|n| n.to_str());
    if matches!(name, Some("marked.csv" | "gmail-queries.txt")) {
        bail!("{db} is the name of an export file, so exporting would overwrite the database");
    }
    let store = SqliteStore::open(Path::new(db))?;
    let folder = Path::new(db).parent().filter(|p| !p.as_os_str().is_empty());
    let sink = ExportFolder(folder.map_or(PathBuf::from("."), Path::to_path_buf));
    ui::tui::run(&store, &sink)
}
