/// Gmail labels that keep a message out of suggestions and group marking.
pub const PROTECTED_LABELS: [&str; 2] = ["Starred", "Important"];

/// Labels that show an export is in English. `Spam` and `Important` are left
/// out, because other languages write them the same way.
pub const ENGLISH_ONLY_LABELS: [&str; 5] = ["Inbox", "Archived", "Opened", "Unread", "Starred"];

/// One email as read from the mailbox.
pub struct Message {
    pub message_id: String,
    /// RFC 3339, empty if the header was missing or unreadable.
    pub date: String,
    pub sender: String,
    pub subject: String,
    /// Gmail labels, comma separated.
    pub labels: String,
    /// Has a `List-Unsubscribe` header.
    pub newsletter: bool,
    /// Bytes it takes in the mbox.
    pub size: u64,
    pub attachments: Vec<Attachment>,
}

pub struct Attachment {
    pub name: String,
    pub size: u64,
}

/// A stored message, without its attachments.
#[derive(Clone, Debug)]
pub struct Summary {
    pub id: i64,
    pub message_id: String,
    pub date: String,
    pub sender: String,
    pub subject: String,
    pub size: u64,
    pub marked: bool,
    pub protected: bool,
}

pub fn domain_of(sender: &str) -> &str {
    sender
        .rsplit_once('@')
        .map_or("(unknown)", |(_, domain)| domain)
}
