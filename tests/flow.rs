//! The use cases with the real mbox reader and an in-memory database.
use mbox_cleaner::app::ports::{MailSource, MailStore};
use mbox_cleaner::app::{import, toggle_group};
use mbox_cleaner::domain::cleanup::{Selection, View};
use mbox_cleaner::domain::message::Message;
use mbox_cleaner::infra::mbox::MboxFile;
use mbox_cleaner::infra::sqlite::SqliteStore;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const SAMPLE: &str = "tests/fixtures/sample.mbox";

fn sample() -> SqliteStore {
    let mut source = MboxFile::open(Path::new(SAMPLE)).unwrap();
    let mut store = SqliteStore::create(Path::new(":memory:")).unwrap();
    import(&mut source, &mut store, &mut |_, _| {}).unwrap();
    store
}

#[test]
fn reads_headers_and_does_not_split_on_from_in_a_body() {
    let store = sample();
    assert_eq!(store.totals().unwrap().count, 4);
    let shop = store
        .messages(&Selection::Sender("news@shop.example".into()))
        .unwrap();
    assert_eq!(shop.len(), 3);
    assert_eq!(shop[0].subject, "Café sale");
    assert!(shop[0].date.starts_with("2019-01-01"));
}

#[test]
fn marking_a_group_spares_protected_mail() {
    let store = sample();
    let senders = store.groups(View::Senders).unwrap();
    let shop = senders
        .iter()
        .find(|g| g.name == "news@shop.example")
        .unwrap();
    toggle_group(&store, shop).unwrap();
    assert_eq!(store.totals().unwrap().marked, 2);
    toggle_group(&store, shop).unwrap();
    assert_eq!(store.totals().unwrap().marked, 0);
}

#[test]
fn every_group_lists_as_many_messages_as_it_counts() {
    let store = sample();
    for view in View::ALL {
        for group in store.groups(view).unwrap() {
            let messages = store.messages(&group.selection).unwrap();
            assert_eq!(messages.len() as u64, group.count, "{}", group.name);
        }
    }
}

#[test]
fn a_failed_import_keeps_the_previous_data() {
    let mut store = sample();
    let mut source = MboxFile::open(Path::new("Cargo.toml")).unwrap();
    assert!(import(&mut source, &mut store, &mut |_, _| {}).is_err());
    assert_eq!(store.totals().unwrap().count, 4);
}

/// Gives one message, then fails.
struct FailsHalfway(bool);

impl MailSource for FailsHalfway {
    fn next_message(&mut self) -> anyhow::Result<Option<Message>> {
        anyhow::ensure!(!std::mem::replace(&mut self.0, true), "disk error");
        Ok(Some(Message {
            message_id: "new@test".into(),
            date: String::new(),
            sender: "new@test.example".into(),
            subject: "new".into(),
            labels: String::new(),
            newsletter: false,
            size: 1,
            attachments: Vec::new(),
        }))
    }

    fn snapshot_date(&self) -> Option<String> {
        None
    }

    fn progress(&self) -> (u64, u64) {
        (0, 0)
    }
}

#[test]
fn a_failure_after_an_insert_rolls_everything_back() {
    let mut store = sample();
    store.mark(&Selection::All).unwrap();
    let marked = store.totals().unwrap().marked;
    assert!(import(&mut FailsHalfway(false), &mut store, &mut |_, _| {}).is_err());
    let totals = store.totals().unwrap();
    assert_eq!((totals.count, totals.marked), (4, marked));
}

#[test]
fn a_stale_row_is_not_marked() {
    let store = sample();
    let mut shown = store.messages(&Selection::All).unwrap().remove(0);
    shown.message_id = "replaced@test".into();
    assert!(!store.toggle_message(&shown).unwrap());
    assert_eq!(store.totals().unwrap().marked, 0);
}

/// A new empty file of our own, removed even if the test fails.
struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str) -> TempFile {
        let nanos = UNIX_EPOCH.elapsed().unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("mbox-{name}-{}-{nanos}", std::process::id()));
        std::fs::File::create_new(&path).unwrap();
        TempFile(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn translated_labels_are_reported_as_unprotected() {
    let file = TempFile::new("labels");
    std::fs::write(
        &file.0,
        "From a Tue Jan 01 00:00:00 2019\nX-Gmail-Labels: Spam,Important,Com estrela\n\nhola\n",
    )
    .unwrap();
    let mut source = MboxFile::open(&file.0).unwrap();
    let mut store = SqliteStore::create(Path::new(":memory:")).unwrap();
    import(&mut source, &mut store, &mut |_, _| {}).unwrap();
    assert!(store.totals().unwrap().protection_unknown);
    assert!(!sample().totals().unwrap().protection_unknown);
}

#[test]
fn a_row_that_became_protected_is_not_marked() {
    let store = sample();
    let mut shown = store.messages(&Selection::All).unwrap().remove(0);
    shown.protected = !shown.protected;
    assert!(!store.toggle_message(&shown).unwrap());
}
