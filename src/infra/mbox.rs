//! Stream an mbox file, holding one message in memory at a time.
use crate::app::ports::MailSource;
use crate::domain::message::{Attachment, Message};
use anyhow::{Context, Result, ensure};
use mail_parser::{DateTime, MessageParser};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::time::UNIX_EPOCH;

pub struct MboxFile {
    reader: BufReader<File>,
    total: u64,
    modified: Option<String>,
    read: u64,
    /// The separator line of the next message, once it has been read.
    next_start: Option<Vec<u8>>,
    started: bool,
}

impl MboxFile {
    pub fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
        let metadata = file.metadata()?;
        let total = metadata.len();
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .and_then(|since| i64::try_from(since.as_secs()).ok())
            .map(|seconds| DateTime::from_timestamp(seconds).to_rfc3339());
        Ok(MboxFile {
            reader: BufReader::with_capacity(1 << 20, file),
            total,
            modified,
            read: 0,
            next_start: None,
            started: false,
        })
    }

    /// The bytes of the next message, separator line included.
    fn next_raw(&mut self) -> Result<Option<Vec<u8>>> {
        let mut message = self.next_start.take().unwrap_or_default();
        let mut previous_blank = message.is_empty();
        let mut line = Vec::new();
        loop {
            line.clear();
            let length = self.reader.read_until(b'\n', &mut line)?;
            if length == 0 {
                break;
            }
            self.read += length as u64;
            if previous_blank && is_separator(&line) {
                self.started = true;
                if !message.is_empty() {
                    self.next_start = Some(line);
                    return Ok(Some(message));
                }
            }
            previous_blank = line == b"\n" || line == b"\r\n";
            if self.started {
                message.extend_from_slice(&line);
            }
        }
        ensure!(
            self.started || self.total == 0,
            "no messages found: is this an mbox file?"
        );
        Ok((!message.is_empty()).then_some(message))
    }
}

/// `From someone <weekday month day time year>`. Checking the year stops a body
/// line that merely starts with "From " from splitting a message in two.
fn is_separator(line: &[u8]) -> bool {
    let line = line.trim_ascii_end();
    line.starts_with(b"From ")
        && line.len() > 9
        && line[line.len() - 4..].iter().all(u8::is_ascii_digit)
        && line.contains(&b':')
}

impl MailSource for MboxFile {
    fn next_message(&mut self) -> Result<Option<Message>> {
        Ok(self.next_raw()?.map(|raw| parse(&raw)))
    }

    fn snapshot_date(&self) -> Option<String> {
        self.modified.clone()
    }

    fn progress(&self) -> (u64, u64) {
        (self.read, self.total)
    }
}

/// An unreadable message is still kept, so that its size is counted.
fn parse(raw: &[u8]) -> Message {
    // The "From " separator line is not a header.
    let body = raw
        .iter()
        .position(|&b| b == b'\n')
        .map_or(raw, |end| &raw[end + 1..]);
    let parsed = MessageParser::default().parse(body);
    let mail = parsed.as_ref();

    let sender = mail
        .and_then(|m| m.from())
        .and_then(|from| from.first())
        .and_then(|a| a.address())
        .unwrap_or("(unknown)")
        .to_lowercase();
    let header = |name: &'static str| {
        mail.and_then(|m| m.headers().get(name))
            .map(|h| decode_words(&String::from_utf8_lossy(h.raw_value())))
            .unwrap_or_default()
    };

    Message {
        message_id: mail.and_then(|m| m.message_id()).unwrap_or("").to_string(),
        date: mail
            .and_then(|m| m.date())
            .map(|d| d.to_rfc3339())
            .unwrap_or_default(),
        sender,
        subject: mail
            .and_then(|m| m.subject())
            .unwrap_or("(no subject)")
            .to_string(),
        labels: normalize_labels(&header("X-Gmail-Labels")),
        newsletter: !header("List-Unsubscribe").is_empty(),
        size: raw.len() as u64,
        attachments: mail
            .map(|m| {
                m.attachments()
                    .map(|part| Attachment {
                        name: part.attachment_name().unwrap_or("(unnamed)").to_string(),
                        size: part.decoded_len() as u64,
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// Gmail encodes non-ASCII labels as RFC 2047 words; reuse the subject decoder.
fn decode_words(value: &str) -> String {
    let header = format!("Subject: {}\r\n\r\n", value.trim());
    MessageParser::default()
        .parse(header.as_bytes())
        .and_then(|m| m.subject().map(str::to_string))
        .unwrap_or_default()
}

/// One comma-separated list with no padding, however the header was folded.
fn normalize_labels(value: &str) -> String {
    value
        .split(',')
        .map(str::trim)
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folded_label_list_is_stored_without_padding() {
        let raw = b"From a Tue Jan 01 00:00:00 2019\nX-Gmail-Labels: Inbox,\n Starred\n\nhi\n";
        assert_eq!(parse(raw).labels, "Inbox,Starred");
    }
}
