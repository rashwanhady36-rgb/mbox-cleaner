//! Runs the built program, the terminal screen included.
use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const BINARY: &str = env!("CARGO_BIN_EXE_mbox-cleaner");
const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sample.mbox");

/// A fresh folder, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("mbox-e2e-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(BINARY)
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn import_then_report() {
    let folder = Folder::new("report");
    let imported = folder.run(&["import", SAMPLE]);
    assert!(imported.status.success(), "{}", text(&imported.stderr));
    assert!(text(&imported.stderr).contains("Imported 4 messages"));

    let report = folder.run(&["report"]);
    let out = text(&report.stdout);
    assert!(report.status.success());
    assert!(out.starts_with("4 messages"), "{out}");
    assert!(out.contains("Promotions"), "{out}");
    assert!(out.contains("news@shop.example"), "{out}");
}

#[test]
fn report_survives_a_closed_pipe() {
    let folder = Folder::new("pipe");
    assert!(folder.run(&["import", SAMPLE]).status.success());
    // Closed before the program starts, so its first write is sure to fail.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let out = Command::new(BINARY)
        .arg("report")
        .current_dir(&folder.0)
        .stdout(writer)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out.stderr));
}

#[test]
fn explains_what_went_wrong() {
    let folder = Folder::new("errors");
    std::fs::write(folder.0.join("notes.txt"), "not mail\n").unwrap();
    for (args, expected) in [
        (&["import", "missing.mbox"][..], "cannot open"),
        (&["import", "notes.txt"][..], "is this an mbox file"),
        (&["report", "absent.db"][..], "not found"),
        (&["nonsense"][..], "usage:"),
    ] {
        let out = folder.run(args);
        assert!(!out.status.success(), "{args:?}");
        assert!(
            text(&out.stderr).contains(expected),
            "{}",
            text(&out.stderr)
        );
    }
}

/// The program running in a pseudo-terminal, with its screen kept up to date.
struct Terminal {
    screen: Arc<Mutex<vt100::Parser>>,
    keys: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
}

impl Terminal {
    fn start(folder: &Path) -> Terminal {
        let rows = NonZeroU16::new(30).unwrap();
        let cols = NonZeroU16::new(120).unwrap();
        let size = PtySize {
            rows: rows.get(),
            cols: cols.get(),
            pixel_width: 0,
            pixel_height: 0,
        };
        let pty = native_pty_system().openpty(size).unwrap();
        let mut command = CommandBuilder::new(BINARY);
        command.arg("tui");
        command.cwd(folder);
        let child = pty.slave.spawn_command(command).unwrap();
        let mut output = pty.master.try_clone_reader().unwrap();
        let keys = pty.master.take_writer().unwrap();
        let screen = Arc::new(Mutex::new(vt100::Parser::new(rows, cols, 0)));
        let writer = Arc::clone(&screen);
        let master = pty.master;
        std::thread::spawn(move || {
            let _keep_open = master;
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = output.read(&mut buffer) {
                writer.lock().unwrap().process(&buffer[..n]);
            }
        });
        Terminal {
            screen,
            keys,
            child,
        }
    }

    fn wait_for(&self, expected: &str) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let contents = self.screen.lock().unwrap().screen().contents();
            if contents.contains(expected) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "never saw {expected:?} on:\n{contents}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn press(&mut self, keys: &str) {
        self.keys.write_all(keys.as_bytes()).unwrap();
        self.keys.flush().unwrap();
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

#[test]
fn open_a_sender_mark_it_and_export() {
    let folder = Folder::new("tui");
    assert!(folder.run(&["import", SAMPLE]).status.success());

    let mut terminal = Terminal::start(&folder.0);
    terminal.wait_for("Newsletters and mailing lists");
    terminal.press("2");
    terminal.wait_for("news@shop.example");
    terminal.press("\r");
    terminal.wait_for("Weekend deals");
    terminal.press("\x7f"); // backspace
    terminal.wait_for("Messages Group");
    terminal.press(" ");
    terminal.wait_for("Marked: 2 messages");
    terminal.press("e");
    terminal.wait_for("Exported 2 messages");
    terminal.press("q");
    assert!(terminal.child.wait().unwrap().success());

    let csv = std::fs::read_to_string(folder.0.join("marked.csv")).unwrap();
    assert!(
        csv.contains("Weekend deals") && !csv.contains("Your receipt"),
        "{csv}"
    );
    let queries = std::fs::read_to_string(folder.0.join("gmail-queries.txt")).unwrap();
    assert_eq!(
        queries,
        "from:news@shop.example -is:starred -is:important before:2019/01/02\n"
    );
}

#[cfg(unix)]
#[test]
fn refuses_an_export_file_that_links_to_the_database() {
    let folder = Folder::new("link");
    assert!(folder.run(&["import", SAMPLE]).status.success());
    std::os::unix::fs::symlink("mail.db", folder.0.join("marked.csv")).unwrap();
    let out = folder.run(&["tui"]);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("would destroy it"));
}
