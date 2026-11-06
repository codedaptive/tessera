//! `sql_row`: a row PersistenceKit read, as the `ColumnSource` the `*_from_row` functions take.

use std::collections::BTreeMap;

use persistence_kit::{StorageRow, TypedValue};

use super::row_error::RowError;
use super::sql_value::SqlValue;

/// `row` with each value as its SQLite storage class. A reader that skips the Kit's `open` gets `Int` for every
/// INTEGER and `Text` for every TEXT column; a writer gets the declared types, `Int` and `Text`, the same. A `Bool`
/// reads as 1 or 0, as the Kit stores it. Any other Kit value (a blob, JSON bytes, a UUID, ...) is
/// `RowError::Unsupported`: no store column holds one, so the file was not written by this store.
pub fn sql_row(row: StorageRow) -> Result<BTreeMap<String, SqlValue>, RowError> {
    row.values
        .into_iter()
        .map(|(column, value)| {
            let value = match value {
                TypedValue::Null => SqlValue::Null,
                TypedValue::Int(number) => SqlValue::Integer(number),
                TypedValue::Bool(flag) => SqlValue::Integer(i64::from(flag)),
                TypedValue::Float(number) => SqlValue::Real(number),
                TypedValue::Text(text) => SqlValue::Text(text),
                other => {
                    return Err(RowError::Unsupported {
                        column,
                        found: other.type_description(),
                    })
                }
            };
            Ok((column, value))
        })
        .collect()
}
