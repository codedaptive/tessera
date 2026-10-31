//! `coordinate`: an edge's optional line or column.

use super::integer::integer;
use crate::store::row::{ColumnSource, RowError, SqlValue, ABSENT_COORDINATE};

/// The coordinate in `column`, or `None` when it holds `ABSENT_COORDINATE`, is NULL or is absent. Any other value
/// reads as `integer` reads it, so a different negative number is `RowError::OutOfRange`.
pub(in crate::store::row) fn coordinate<R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<Option<u32>, RowError> {
    match row.column(column) {
        None | Some(SqlValue::Null) => Ok(None),
        Some(SqlValue::Integer(ABSENT_COORDINATE)) => Ok(None),
        Some(_) => integer(row, column).map(Some),
    }
}
