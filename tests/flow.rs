//! The use cases with the real mbox reader and an in-memory database.
use mbox_cleaner::app::ports::MailStore;
use mbox_cleaner::app::{import, toggle_group};
use mbox_cleaner::domain::cleanup::{Selection, View};
use mbox_cleaner::infra::mbox::MboxFile;
use mbox_cleaner::infra::sqlite::SqliteStore;
use std::path::Path;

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
