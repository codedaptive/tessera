//! `error_severity_errors`: files whose stored `errors` hold an error-severity entry.

use persistence_kit::{Column, StoragePredicate};

/// `files.errors LIKE '%"severity":"error"%'`. Exact for what store writes: the only writer of `errors` is
/// `row/file_record_to_columns.rs` through serde_json's compact form (`row/write/json.rs`), so an error-severity
/// entry is stored `"severity":"error"` and a warning `"severity":"warning"`; a quote inside a message is stored
/// `\"`, so message text cannot match; NULL, `[]` and lists without the token do not match. A hand-corrupted row
/// that is not a JSON list but holds the token is counted here, while `row/file_record_from_row.rs` decodes it as
/// no errors.
pub(in crate::database) fn error_severity_errors() -> StoragePredicate {
    StoragePredicate::LikePattern(Column::new("files", "errors"), r#"%"severity":"error"%"#.to_string(), None)
}
