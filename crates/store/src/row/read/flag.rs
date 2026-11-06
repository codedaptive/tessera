//! `flag`: a 0/1 column read as a boolean.

use crate::row::ColumnSource;
use crate::row::SqlValue;

/// True exactly when `column` holds the number 1 (the fork's `row.x === 1`). Absent, NULL, 0, text and any other
/// number are false.
pub(in crate::store::row) fn flag<R: ColumnSource + ?Sized>(row: &R, column: &'static str) -> bool {
    match row.column(column) {
        Some(SqlValue::Integer(value)) => *value == 1,
        Some(SqlValue::Real(value)) => *value == 1.0,
        _ => false,
    }
}
