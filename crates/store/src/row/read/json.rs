//! `json`: a JSON text column.

use serde::de::DeserializeOwned;

use crate::row::ColumnSource;
use crate::row::SqlValue;

/// The value the JSON text in `column` holds (the fork's `row.x ? safeJsonParse(row.x, undefined) : undefined`).
/// Absent, NULL, a non-text value, empty text, text that does not parse and JSON that is not of the field's shape
/// are all `None`.
pub(in crate::store::row) fn json<T: DeserializeOwned, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Option<T> {
    match row.column(column) {
        Some(SqlValue::Text(value)) if !value.is_empty() => serde_json::from_str(value).ok(),
        _ => None,
    }
}
