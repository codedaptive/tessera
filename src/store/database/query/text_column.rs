//! `text_column`: borrow a required text value from a projected database row.

use std::collections::BTreeMap;

use crate::store::database::base::store_error::StoreError;
use crate::store::row::{RowError, SqlValue};

/// A required text column, borrowed so selecting ids and matching names need not copy row values.
pub(in crate::store::database) fn text_column<'a>(
    row: &'a BTreeMap<String, SqlValue>,
    column: &'static str,
) -> Result<&'a str, StoreError> {
    match row.get(column) {
        Some(SqlValue::Text(value)) => Ok(value),
        found => Err(StoreError::Row(RowError::WrongType {
            column,
            expected: "text",
            found: found.cloned().unwrap_or(SqlValue::Null),
        })),
    }
}
