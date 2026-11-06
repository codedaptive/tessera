//! `json`: a value written as JSON text.

use serde::Serialize;

use crate::row::RowError;
use crate::row::SqlValue;

/// `value` as compact JSON text, or NULL for `None` (the fork's `x ? JSON.stringify(x) : null`). An empty list is
/// truthy in JavaScript, so it is written as `[]`, not NULL. Object keys keep their order (serde_json
/// `preserve_order`). A value serde cannot encode is `RowError::Unencodable` naming `column`; the shared types
/// written here (string lists, JSON objects, extraction errors) always encode.
pub(in crate::store::row) fn json<T: Serialize + ?Sized>(
    column: &'static str,
    value: Option<&T>,
) -> Result<SqlValue, RowError> {
    match value {
        None => Ok(SqlValue::Null),
        Some(value) => serde_json::to_string(value)
            .map(SqlValue::Text)
            .map_err(|error| RowError::Unencodable {
                column,
                reason: error.to_string(),
            }),
    }
}
