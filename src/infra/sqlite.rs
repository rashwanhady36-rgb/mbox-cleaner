//! SQLite schema and queries.
use crate::app::ports::MailStore;
use crate::domain::cleanup::{Group, LARGE_BYTES, OLD_AFTER_YEARS, Rule, Selection, Totals, View};
use crate::domain::message::{ENGLISH_ONLY_LABELS, Message, PROTECTED_LABELS, Summary, domain_of};
use anyhow::{Context, Result};
use rusqlite::{Connection, Row, params};
use std::collections::BTreeSet;
use std::path::Path;

/// Most rows a screen shows.
const ROW_LIMIT: usize = 2000;

const SCHEMA: &str = "
    DROP TABLE IF EXISTS attachments;
    DROP TABLE IF EXISTS messages;
    DROP TABLE IF EXISTS mailbox;
    CREATE TABLE mailbox (snapshot TEXT);
    CREATE TABLE messages (
      id INTEGER PRIMARY KEY,
      message_id TEXT NOT NULL,
      date TEXT NOT NULL,            -- RFC 3339, '' if unknown
      sender TEXT NOT NULL,
      domain TEXT NOT NULL,
      subject TEXT NOT NULL,
      labels TEXT NOT NULL,          -- Gmail labels, comma separated
      newsletter INTEGER NOT NULL,   -- has a List-Unsubscribe header
      size INTEGER NOT NULL,         -- bytes in the mbox
      marked INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE attachments (message INTEGER NOT NULL, name TEXT NOT NULL, size INTEGER NOT NULL);
    CREATE INDEX messages_sender ON messages(sender);
    CREATE INDEX messages_size ON messages(size);";

const YEAR: &str = "CASE date WHEN '' THEN '(unknown)' ELSE substr(date,1,4) END";
const STATS: &str = "count(*), coalesce(sum(size),0), coalesce(sum(marked),0)";

pub struct SqliteStore {
    conn: Connection,
}

impl SqliteStore {
    /// Creates the file if it is missing.
    pub fn create(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)
            .with_context(|| format!("cannot open database {}", path.display()))?;
        Ok(SqliteStore { conn })
    }

    pub fn open(path: &Path) -> Result<Self> {
        anyhow::ensure!(
            path.exists(),
            "{} not found. Run `mbox-cleaner import <file.mbox>` first.",
            path.display()
        );
        Self::create(path)
    }

    fn summaries(&self, filter: &str, value: &str, limit: usize) -> Result<Vec<Summary>> {
        let protected = protected_sql();
        let mut statement = self.conn.prepare(&format!(
            "SELECT id, message_id, date, sender, subject, size, marked, {protected}
             FROM messages WHERE ({filter}) AND ?1 IS ?1 ORDER BY size DESC, id LIMIT {limit}"
        ))?;
        let rows = statement.query_map([value], |row| {
            Ok(Summary {
                id: row.get(0)?,
                message_id: row.get(1)?,
                date: row.get(2)?,
                sender: row.get(3)?,
                subject: row.get(4)?,
                size: row.get(5)?,
                marked: row.get(6)?,
                protected: row.get(7)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn group(&self, name: &str, selection: Selection) -> Result<Group> {
        let (filter, value) = filter(&selection);
        // `?1 IS ?1` keeps the parameter count the same for filters that ignore it.
        let sql = format!("SELECT {STATS} FROM messages WHERE ({filter}) AND ?1 IS ?1");
        let group = self.conn.query_row(&sql, [value], |row| {
            Ok(Group {
                name: name.to_string(),
                selection: selection.clone(),
                count: row.get(0)?,
                bytes: row.get(1)?,
                marked: row.get(2)?,
            })
        })?;
        Ok(group)
    }

    fn grouped_by(&self, column: &str, selection: fn(String) -> Selection) -> Result<Vec<Group>> {
        let mut statement = self.conn.prepare(&format!(
            "SELECT {column}, {STATS} FROM messages GROUP BY 1 ORDER BY 3 DESC, 1 LIMIT {ROW_LIMIT}"
        ))?;
        let rows = statement.query_map([], |row: &Row| {
            let name: String = row.get(0)?;
            Ok(Group {
                selection: selection(name.clone()),
                name,
                count: row.get(1)?,
                bytes: row.get(2)?,
                marked: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn suggestions(&self) -> Result<Vec<Group>> {
        let mut groups = Vec::new();
        for rule in Rule::ALL {
            let group = self.group(rule.title(), Selection::Rule(rule))?;
            if group.count > 0 {
                groups.push(group);
            }
        }
        Ok(groups)
    }

    /// A message can carry several labels, so these totals overlap.
    fn labels(&self) -> Result<Vec<Group>> {
        let mut names = BTreeSet::new();
        let mut statement = self.conn.prepare("SELECT DISTINCT labels FROM messages")?;
        for labels in statement.query_map([], |row| row.get::<_, String>(0))? {
            names.extend(
                labels?
                    .split(',')
                    .filter(|l| !l.is_empty())
                    .map(str::to_string),
            );
        }
        let mut groups = names
            .iter()
            .map(|name| self.group(name, Selection::Label(name.clone())))
            .collect::<Result<Vec<_>>>()?;
        groups.sort_by_key(|g| std::cmp::Reverse(g.bytes));
        Ok(groups)
    }

    fn set_marked(&self, filter: &str, value: &str, marked: bool) -> Result<()> {
        let sql = format!("UPDATE messages SET marked = ?2 WHERE ({filter}) AND ?1 IS ?1");
        self.conn.execute(&sql, params![value, marked])?;
        Ok(())
    }
}

fn has_label(label: &str) -> String {
    format!("instr(','||labels||',', ',{label},') > 0")
}

fn protected_sql() -> String {
    format!("({})", PROTECTED_LABELS.map(has_label).join(" OR "))
}

fn rule_sql(rule: Rule) -> String {
    match rule {
        Rule::SpamAndTrash => format!("{} OR {}", has_label("Spam"), has_label("Trash")),
        Rule::Promotions => has_label("Category Promotions"),
        Rule::Social => has_label("Category Social"),
        Rule::Newsletters => "newsletter = 1".into(),
        Rule::Large => format!("size > {LARGE_BYTES}"),
        Rule::Old => {
            format!("date != '' AND date < strftime('%Y-%m-%d','now','-{OLD_AFTER_YEARS} years')")
        }
    }
}

/// The SQL condition for a selection, and the value bound to its `?1`.
/// Text from mail is only ever bound, never pasted into the SQL.
fn filter(selection: &Selection) -> (String, &str) {
    match selection {
        Selection::All => ("1".into(), ""),
        Selection::Sender(sender) => ("sender = ?1".into(), sender),
        Selection::Domain(domain) => ("domain = ?1".into(), domain),
        Selection::Year(year) => (format!("{YEAR} = ?1"), year),
        Selection::Label(label) => ("instr(','||labels||',', ','||?1||',') > 0".into(), label),
        Selection::Rule(rule) => (
            format!("({}) AND NOT {}", rule_sql(*rule), protected_sql()),
            "",
        ),
    }
}

fn insert(conn: &Connection, message: &Message) -> Result<()> {
    conn.prepare_cached(
        "INSERT INTO messages (message_id, date, sender, domain, subject, labels, newsletter, size)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
    )?
    .execute(params![
        message.message_id,
        message.date,
        message.sender,
        domain_of(&message.sender),
        message.subject,
        message.labels,
        message.newsletter,
        message.size,
    ])?;
    let id = conn.last_insert_rowid();
    for attachment in &message.attachments {
        conn.prepare_cached("INSERT INTO attachments (message, name, size) VALUES (?1,?2,?3)")?
            .execute(params![id, attachment.name, attachment.size])?;
    }
    Ok(())
}

impl MailStore for SqliteStore {
    fn replace_all(
        &mut self,
        snapshot: Option<&str>,
        next: &mut dyn FnMut() -> Result<Option<Message>>,
    ) -> Result<()> {
        let transaction = self.conn.transaction()?;
        transaction.execute_batch(SCHEMA)?;
        transaction.execute("INSERT INTO mailbox (snapshot) VALUES (?1)", [snapshot])?;
        while let Some(message) = next()? {
            insert(&transaction, &message)?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn totals(&self) -> Result<Totals> {
        let known = ENGLISH_ONLY_LABELS.map(has_label).join(" OR ");
        let totals = self.conn.query_row(
            &format!(
                "SELECT count(*), coalesce(sum(size),0), coalesce(sum(marked),0),
                        coalesce(sum(size*marked),0), count(*) > 0 AND NOT max({known})
                 FROM messages"
            ),
            [],
            |row| {
                Ok(Totals {
                    count: row.get(0)?,
                    bytes: row.get(1)?,
                    marked: row.get(2)?,
                    marked_bytes: row.get(3)?,
                    protection_unknown: row.get::<_, Option<bool>>(4)?.unwrap_or(false),
                })
            },
        )?;
        Ok(totals)
    }

    fn groups(&self, view: View) -> Result<Vec<Group>> {
        match view {
            View::Suggestions => self.suggestions(),
            View::Senders => self.grouped_by("sender", Selection::Sender),
            View::Domains => self.grouped_by("domain", Selection::Domain),
            View::Years => self.grouped_by(YEAR, Selection::Year),
            View::Labels => self.labels(),
            View::Largest => Ok(Vec::new()),
        }
    }

    fn messages(&self, selection: &Selection) -> Result<Vec<Summary>> {
        let (filter, value) = filter(selection);
        self.summaries(&filter, value, ROW_LIMIT)
    }

    fn all_messages(&self) -> Result<(Vec<Summary>, Option<String>)> {
        // One read transaction, so an import cannot commit between the two reads.
        let read = self.conn.unchecked_transaction()?;
        let messages = self.summaries("1", "", i64::MAX as usize)?;
        let snapshot = read
            .query_row("SELECT snapshot FROM mailbox", [], |row| row.get(0))
            .context("cannot read the mailbox date: import the mbox again")?;
        Ok((messages, snapshot))
    }

    fn has_unmarked(&self, selection: &Selection) -> Result<bool> {
        let (filter, value) = filter(selection);
        let protected = protected_sql();
        let sql = format!(
            "SELECT EXISTS (SELECT 1 FROM messages
             WHERE ({filter}) AND ?1 IS ?1 AND marked = 0 AND NOT {protected})"
        );
        Ok(self.conn.query_row(&sql, [value], |row| row.get(0))?)
    }

    fn mark(&self, selection: &Selection) -> Result<()> {
        let (filter, value) = filter(selection);
        let unprotected = format!("({filter}) AND NOT {}", protected_sql());
        self.set_marked(&unprotected, value, true)
    }

    fn unmark(&self, selection: &Selection) -> Result<()> {
        let (filter, value) = filter(selection);
        self.set_marked(&filter, value, false)
    }

    fn toggle_message(&self, shown: &Summary) -> Result<bool> {
        // An import from another process reuses IDs, so match the content too.
        let protected = protected_sql();
        let changed = self.conn.execute(
            &format!(
                "UPDATE messages SET marked = 1 - marked
                 WHERE id = ?1 AND message_id = ?2 AND sender = ?3 AND size = ?4 AND date = ?5
                   AND subject = ?6 AND {protected} = ?7"
            ),
            params![
                shown.id,
                shown.message_id,
                shown.sender,
                shown.size,
                shown.date,
                shown.subject,
                shown.protected
            ],
        )?;
        Ok(changed == 1)
    }
}
