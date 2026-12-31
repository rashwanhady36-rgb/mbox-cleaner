//! What the use cases need from the outside world.
use crate::domain::cleanup::{Group, Selection, Totals, View};
use crate::domain::message::{Message, Summary};
use anyhow::Result;

pub trait MailSource {
    fn next_message(&mut self) -> Result<Option<Message>>;
    /// When the mailbox was written (RFC 3339), if known.
    fn snapshot_date(&self) -> Option<String>;
    /// (bytes read, bytes in total)
    fn progress(&self) -> (u64, u64);
}

pub trait MailStore {
    /// All or nothing: on error the previous contents stay.
    fn replace_all(
        &mut self,
        snapshot: Option<&str>,
        next: &mut dyn FnMut() -> Result<Option<Message>>,
    ) -> Result<()>;
    fn totals(&self) -> Result<Totals>;
    /// Empty for [`View::Largest`], which lists messages.
    fn groups(&self, view: View) -> Result<Vec<Group>>;
    /// Biggest first.
    fn messages(&self, selection: &Selection) -> Result<Vec<Summary>>;
    /// Every message and the mailbox's date, both from the same import.
    fn all_messages(&self) -> Result<(Vec<Summary>, Option<String>)>;
    /// Whether any unprotected message in the selection is not marked.
    fn has_unmarked(&self, selection: &Selection) -> Result<bool>;
    /// Marks the unprotected messages only.
    fn mark(&self, selection: &Selection) -> Result<()>;
    fn unmark(&self, selection: &Selection) -> Result<()>;
    /// False, and nothing changes, if the stored message is no longer the one shown.
    fn toggle_message(&self, shown: &Summary) -> Result<bool>;
}

pub trait ExportSink {
    fn write(&self, marked: &[Summary], queries: &[String]) -> Result<()>;
}
