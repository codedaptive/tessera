//! `row_text`: one text column of a sidecar row.

use persistence_kit::{StorageRow, TypedValue};

/// The `column` of `row` as text. The sidecar writes every text column as `Text`, so anything else is a file this
/// code did not write, reported by `table` and `column`.
pub(super) fn row_text(row: &StorageRow, table: &str, column: &str) -> Result<String, String> {
    match row.get(column) {
        Some(TypedValue::Text(value)) => Ok(value.clone()),
        other => Err(format!(
            "search sidecar: {table}.{column} is {other:?}, not text"
        )),
    }
}
