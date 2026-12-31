//! Terminal front end.
pub mod report;
pub mod tui;

/// Mail text is untrusted: never send its control characters to the terminal.
fn clean(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

pub const UNPROTECTED_WARNING: &str =
    "Warning: no English Gmail labels found, so starred and important mail is NOT protected.";
