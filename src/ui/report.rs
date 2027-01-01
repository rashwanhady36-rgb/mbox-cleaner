use super::{UNPROTECTED_WARNING, clean};
use crate::app::ports::MailStore;
use crate::domain::cleanup::{View, human_size};
use anyhow::Result;
use std::io::Write;

const ROWS: usize = 15;

pub fn print(store: &dyn MailStore, out: &mut dyn Write) -> Result<()> {
    let totals = store.totals()?;
    writeln!(
        out,
        "{} messages, {}",
        totals.count,
        human_size(totals.bytes)
    )?;
    if totals.protection_unknown {
        writeln!(out, "{UNPROTECTED_WARNING}")?;
    }
    for view in [View::Suggestions, View::Senders, View::Years] {
        writeln!(out, "\n{}", view.title())?;
        for group in store.groups(view)?.iter().take(ROWS) {
            writeln!(
                out,
                "  {:>9}  {:>7}  {}",
                human_size(group.bytes),
                group.count,
                clean(&group.name)
            )?;
        }
    }
    Ok(())
}
