//! `required`: the value of a column the row must have.

use crate::store::row::{ColumnSource, RowError, SqlValue};

/// The value of `column`, or `RowError::MissingColumn` when the row has no such column.
pub(super) fn required<'r, R: ColumnSource + ?Sized>(
    row: &'r R,
    column: &'static str,
) -> Result<&'r SqlValue, RowError> {
    row.column(column).ok_or(RowError::MissingColumn { column })
}
