//! The valid records among record texts, sorted by root (fork 4fdda779 project-registry.ts:291-305).

use super::{parse_record, RegisteredProject};
use serde_json::Value;

/// The records among `texts` that `parse_record` accepts against the string `root` each names, sorted by root; a
/// text that is not JSON, names no string root, or fails `parse_record` is dropped.
pub(super) fn valid_records_by_root(texts: impl IntoIterator<Item = String>) -> Vec<RegisteredProject> {
    let mut records: Vec<RegisteredProject> = texts
        .into_iter()
        .filter_map(|text| {
            let value: Value = serde_json::from_str(&text).ok()?;
            parse_record(&text, value.get("root")?.as_str()?)
        })
        .collect();
    records.sort_by(|a, b| a.root.cmp(&b.root));
    records
}
