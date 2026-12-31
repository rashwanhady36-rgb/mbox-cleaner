//! Write `marked.csv` and `gmail-queries.txt`.
use crate::app::ports::ExportSink;
use crate::domain::message::Summary;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

pub struct ExportFolder(pub PathBuf);

const CSV: &str = "marked.csv";
const QUERIES: &str = "gmail-queries.txt";

impl ExportFolder {
    /// Whether an export file is `path` itself, by name or through a link.
    pub fn would_overwrite(&self, path: &Path) -> bool {
        let real = |p: &Path| std::fs::canonicalize(p).ok();
        real(path).is_some_and(|target| {
            [CSV, QUERIES]
                .iter()
                .any(|name| real(&self.0.join(name)).as_ref() == Some(&target))
        })
    }
}

impl ExportSink for ExportFolder {
    fn write(&self, marked: &[Summary], queries: &[String]) -> Result<()> {
        let mut csv = String::from("date,sender,subject,size_bytes,message_id\n");
        for m in marked {
            csv += &format!(
                "{},{},{},{},{}\n",
                quote(&m.date),
                quote(&m.sender),
                quote(&m.subject),
                m.size,
                quote(&m.message_id),
            );
        }
        for (name, content) in [(CSV, csv), (QUERIES, queries.join("\n") + "\n")] {
            let path = self.0.join(name);
            std::fs::write(&path, content)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        Ok(())
    }
}

/// Quote a CSV field. Mail is written by strangers, so also stop spreadsheets
/// from running it as a formula.
fn quote(field: &str) -> String {
    let guard = if field.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        "'"
    } else {
        ""
    };
    format!("\"{guard}{}\"", field.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_and_disarms_formulas() {
        assert_eq!(quote("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(quote("=1+1"), "\"'=1+1\"");
    }
}
