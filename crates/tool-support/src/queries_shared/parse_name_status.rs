//! `parse_name_status`: `git diff --name-status --find-renames -z` output as changed files (fork diff.ts:255-275).
//!
//! vcs has its own crate-private `parse_name_status` (crates/vcs/src/parse_name_status.rs) for a pass run with
//! `--no-renames`, where every record is two fields. This one reads the `--find-renames` pass blast and orphans
//! are to run, where a rename or copy spends three fields and keeps its old path.

use super::{ChangeStatus, ChangedFile};

/// NUL-separated fields, empty ones skipped. A rename (`R096`) or copy (`C075`) spends three fields (code, old
/// path, new path) and is reported as `Renamed` with its old path; every other record spends two: `A` is `Added`,
/// `D` is `Deleted`, any other code `Modified`. Walking the fields with a cursor keeps a rename's old path from
/// pairing with the next record's code. A record cut short by the end of the output is dropped and ends the list.
pub fn parse_name_status(out: &str) -> Vec<ChangedFile> {
    let mut fields = out.split('\0').filter(|f| !f.is_empty());
    let mut files = Vec::new();
    while let Some(code) = fields.next() {
        let status = match code.chars().next() {
            Some('R' | 'C') => ChangeStatus::Renamed,
            Some('A') => ChangeStatus::Added,
            Some('D') => ChangeStatus::Deleted,
            _ => ChangeStatus::Modified,
        };
        let old_path = if status == ChangeStatus::Renamed {
            fields.next()
        } else {
            None
        };
        let Some(path) = fields.next() else { break };
        files.push(ChangedFile {
            path: path.to_owned(),
            status,
            old_path: old_path.map(str::to_owned),
            ranges: Vec::new(),
            hunks: Vec::new(),
            ranges_unread: false,
        });
    }
    files
}
