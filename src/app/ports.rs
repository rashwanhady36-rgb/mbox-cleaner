//! What the use cases need from the outside world.
use crate::domain::cleanup::{Group, Selection, Totals, View};
use crate::domain::message::{Message, Summary};
use anyhow::Result;

pub trait MailSource {
    fn next_message(&mut self) -> Result<Option<Message>>;
    /// (bytes read, bytes in total)
    fn progress(&self) -> (u64, u64);
}

pub trait MailStore {
    /// All or nothing: on error the previous contents stay.
    fn replace_all(&mut self, next: &mut dyn FnMut() -> Result<Option<Message>>) -> Result<()>;
    fn totals(&self) -> Result<Totals>;
    /// Empty for [`View::Largest`], which lists messages.
    fn groups(&self, view: View) -> Result<Vec<Group>>;
    /// Biggest first.
    fn messages(&self, selection: &Selection) -> Result<Vec<Summary>>;
    fn all_messages(&self) -> Result<Vec<Summary>>;
    /// Whether any unprotected message in the selection is not marked.
    fn has_unmarked(&self, selection: &Selection) -> Result<bool>;
    /// Marks the unprotected messages only.
    fn mark(&self, selection: &Selection) -> Result<()>;
    fn unmark(&self, selection: &Selection) -> Result<()>;
    fn toggle_message(&self, id: i64) -> Result<()>;
}

pub trait ExportSink {
    fn write(&self, marked: &[Summary], queries: &[String]) -> Result<()>;
}
