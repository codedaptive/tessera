//! Append runs without repeating the table header.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn append_burndown(path: &Path, row: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    if file.metadata()?.len() == 0 {
        file.write_all(b"| date | commit | status | files | search | callers | callees | impact | node | K-28 |\n|---|---|---|---|---|---|---|---|---|---|\n")?;
    }
    file.write_all(row.as_bytes())
}
