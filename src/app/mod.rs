//! Use cases shared by every front end.
pub mod ports;

use crate::domain::cleanup::{Group, gmail_queries};
use anyhow::Result;
use ports::{ExportSink, MailSource, MailStore};

/// Replace the store's contents with the mailbox. Returns how many were read.
pub fn import(
    source: &mut dyn MailSource,
    store: &mut dyn MailStore,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<u64> {
    let mut read = 0;
    let snapshot = source.snapshot_date();
    store.replace_all(snapshot.as_deref(), &mut || {
        let message = source.next_message()?;
        if message.is_some() {
            read += 1;
            if read % 500 == 0 {
                let (done, total) = source.progress();
                progress(done, total);
            }
        }
        Ok(message)
    })?;
    Ok(read)
}

/// Mark the group's unprotected messages, or unmark the group if they all are already.
pub fn toggle_group(store: &dyn MailStore, group: &Group) -> Result<()> {
    if store.has_unmarked(&group.selection)? {
        store.mark(&group.selection)
    } else {
        store.unmark(&group.selection)
    }
}

pub struct Exported {
    pub messages: usize,
    pub queries: usize,
}

/// Write out what is marked. Nothing is deleted anywhere.
pub fn export(store: &dyn MailStore, sink: &dyn ExportSink) -> Result<Exported> {
    let all = store.all_messages()?;
    let queries = gmail_queries(&all, store.snapshot_date()?.as_deref());
    let marked: Vec<_> = all.into_iter().filter(|m| m.marked).collect();
    sink.write(&marked, &queries)?;
    Ok(Exported {
        messages: marked.len(),
        queries: queries.len(),
    })
}
