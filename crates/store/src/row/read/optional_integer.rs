//! `optional_integer`: an optional integer column.

use super::integer::integer;
use crate::row::ColumnSource;
use crate::row::RowError;
use crate::row::SqlValue;

/// The integer in `column`, or `None` when the column is absent or NULL (the fork's `row.x ?? undefined`).
pub(in crate::store::row) fn optional_integer<T: TryFrom<i64>, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<Option<T>, RowError> {
    match row.column(column) {
        None | Some(SqlValue::Null) => Ok(None),
        Some(_) => integer(row, column).map(Some),
    }
}
