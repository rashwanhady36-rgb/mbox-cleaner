//! What can be browsed, what is worth deleting, and how to find it again in Gmail.
use super::message::Summary;
use std::collections::BTreeMap;

pub const LARGE_BYTES: u64 = 5_000_000;
pub const OLD_AFTER_YEARS: u32 = 3;
/// Keeps each Message-ID search short enough to paste.
const IDS_PER_QUERY: usize = 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Suggestions,
    Senders,
    Domains,
    Years,
    Labels,
    Largest,
}

impl View {
    pub const ALL: [View; 6] = [
        View::Suggestions,
        View::Senders,
        View::Domains,
        View::Years,
        View::Labels,
        View::Largest,
    ];

    pub fn title(self) -> &'static str {
        match self {
            View::Suggestions => "Suggestions",
            View::Senders => "Senders",
            View::Domains => "Domains",
            View::Years => "Years",
            View::Labels => "Labels",
            View::Largest => "Largest",
        }
    }
}

/// A suggested cleanup. Rules never include protected mail, and they can overlap.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rule {
    SpamAndTrash,
    Promotions,
    Social,
    Newsletters,
    Large,
    Old,
}

impl Rule {
    /// Safest to delete first.
    pub const ALL: [Rule; 6] = [
        Rule::SpamAndTrash,
        Rule::Promotions,
        Rule::Social,
        Rule::Newsletters,
        Rule::Large,
        Rule::Old,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Rule::SpamAndTrash => "Spam and Trash",
            Rule::Promotions => "Promotions",
            Rule::Social => "Social notifications",
            Rule::Newsletters => "Newsletters and mailing lists",
            Rule::Large => "Larger than 5 MB",
            Rule::Old => "Older than 3 years",
        }
    }
}

/// A set of messages.
#[derive(Clone, PartialEq, Debug)]
pub enum Selection {
    All,
    Sender(String),
    Domain(String),
    /// Four digits, or `(unknown)`.
    Year(String),
    Label(String),
    Rule(Rule),
}

#[derive(Clone, Debug)]
pub struct Group {
    pub name: String,
    pub selection: Selection,
    pub count: u64,
    pub bytes: u64,
    pub marked: u64,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Totals {
    pub count: u64,
    pub bytes: u64,
    pub marked: u64,
    pub marked_bytes: u64,
    /// No message carries an English Gmail system label, so starred and
    /// important mail cannot be recognized.
    pub protection_unknown: bool,
}

/// Gmail searches that find the marked messages.
///
/// A sender whose unprotected mail is all marked gets one `from:` search,
/// limited to the dates the mailbox covers. Everything else is found by Message-ID.
/// `snapshot` is when the mailbox file was written. Date headers later than that
/// are not believed, and without a believable date there is no `from:` search.
/// Addresses and IDs come from strangers, so any that could change the meaning
/// of a search are left out (they are still listed in the CSV).
pub fn gmail_queries(messages: &[Summary], snapshot: Option<&str>) -> Vec<String> {
    // (something unprotected is marked, something unprotected is not)
    let mut senders: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for m in messages.iter().filter(|m| !m.protected) {
        let state = senders.entry(&m.sender).or_default();
        if m.marked {
            state.0 = true;
        } else {
            state.1 = true;
        }
    }
    // Mail newer than the mailbox was never reviewed. Days compare as text.
    let believable = |date: &str| {
        snapshot
            .and_then(|s| s.get(..10))
            .zip(date.get(..10))
            .is_some_and(|(limit, day)| day <= limit)
    };
    let before = messages
        .iter()
        .filter(|m| believable(&m.date))
        .filter_map(|m| day_after(&m.date))
        .max();
    let whole: Vec<&str> = match before {
        None => Vec::new(),
        Some(_) => senders
            .into_iter()
            .filter(|&(sender, (some, rest))| some && !rest && is_plain_address(sender))
            .map(|(sender, _)| sender)
            .collect(),
    };
    let mut queries: Vec<String> = before
        .map(|before| {
            whole
                .iter()
                .map(|s| format!("from:{s} -is:starred -is:important before:{before}"))
                .collect()
        })
        .unwrap_or_default();

    let ids: Vec<String> = messages
        .iter()
        .filter(|m| {
            // `whole` is sorted. A date the sender search may not cover needs its own.
            let covered = !m.protected
                && believable(&m.date)
                && whole.binary_search(&m.sender.as_str()).is_ok();
            m.marked && !covered
        })
        .filter(|m| is_plain_id(&m.message_id))
        .map(|m| format!("rfc822msgid:{}", m.message_id))
        .collect();
    queries.extend(
        ids.chunks(IDS_PER_QUERY)
            .map(|chunk| format!("{{{}}}", chunk.join(" "))),
    );
    queries
}

fn is_plain_address(address: &str) -> bool {
    address.split_once('@').is_some_and(|(local, domain)| {
        let plain = |s: &str, extra: &str| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
        };
        plain(local, "._%+-") && plain(domain, ".-")
    })
}

fn is_plain_id(id: &str) -> bool {
    !id.is_empty()
        && !id
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "{}()\"".contains(c))
}

/// `2024-12-31T…` becomes `2025/01/01`.
fn day_after(date: &str) -> Option<String> {
    let part = |range| {
        date.get::<std::ops::Range<usize>>(range)?
            .parse::<u32>()
            .ok()
    };
    let (year, month, day) = (part(0..4)?, part(5..7)?, part(8..10)?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (year, month, day) = match (month, day) {
        (12, d) if d >= days_in_month => (year + 1, 1, 1),
        (m, d) if d >= days_in_month => (year, m + 1, 1),
        (m, d) => (year, m, d + 1),
    };
    Some(format!("{year:04}/{month:02}/{day:02}"))
}

pub fn human_size(bytes: u64) -> String {
    let mut value = bytes as f64;
    for unit in ["B", "KB", "MB"] {
        if value < 1000.0 {
            return format!("{value:.0} {unit}");
        }
        value /= 1000.0;
    }
    format!("{value:.1} GB")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(sender: &str, id: &str, marked: bool, protected: bool) -> Summary {
        Summary {
            id: 0,
            message_id: id.into(),
            date: "2024-12-31T23:00:00Z".into(),
            sender: sender.into(),
            subject: String::new(),
            size: 1,
            marked,
            protected,
        }
    }

    #[test]
    fn fully_marked_sender_gets_one_dated_search() {
        let messages = [
            message("a@b.com", "1@t", true, false),
            message("a@b.com", "2@t", false, true),
        ];
        assert_eq!(
            gmail_queries(&messages, Some("2026-01-01")),
            ["from:a@b.com -is:starred -is:important before:2025/01/01"]
        );
    }

    #[test]
    fn partly_marked_sender_is_searched_by_message_id() {
        let messages = [
            message("a@b.com", "1@t", true, false),
            message("a@b.com", "2@t", false, false),
        ];
        assert_eq!(
            gmail_queries(&messages, Some("2026-01-01")),
            ["{rfc822msgid:1@t}"]
        );
    }

    #[test]
    fn hostile_address_and_id_never_reach_a_search() {
        let messages = [message("x} OR {@b.com", "1} in:anywhere", true, false)];
        assert!(gmail_queries(&messages, Some("2026-01-01")).is_empty());
    }

    #[test]
    fn a_date_after_the_snapshot_does_not_widen_the_search() {
        let mut future = message("a@b.com", "2@t", true, false);
        future.date = "2035-01-01T00:00:00Z".into();
        let messages = [message("a@b.com", "1@t", true, false), future];
        assert_eq!(
            gmail_queries(&messages, Some("2026-01-01")),
            [
                "from:a@b.com -is:starred -is:important before:2025/01/01",
                "{rfc822msgid:2@t}"
            ]
        );
    }

    #[test]
    fn without_a_believable_date_only_message_ids_are_searched() {
        let mut undated = message("a@b.com", "1@t", true, false);
        undated.date = String::new();
        assert_eq!(
            gmail_queries(&[undated], Some("2026-01-01")),
            ["{rfc822msgid:1@t}"]
        );
    }

    #[test]
    fn a_sender_search_ends_the_day_after_the_newest_mail() {
        for (newest, before) in [
            ("2024-02-28", "2024/02/29"),
            ("2025-02-28", "2025/03/01"),
            ("2025-04-30", "2025/05/01"),
        ] {
            let mut last = message("a@b.com", "1@t", true, false);
            last.date = format!("{newest}T12:00:00Z");
            assert_eq!(
                gmail_queries(&[last], Some("2026-01-01")),
                [format!(
                    "from:a@b.com -is:starred -is:important before:{before}"
                )]
            );
        }
    }
}
