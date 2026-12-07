//! `id_and_edge`: an `edges` row as its row id and its `Edge`.

use ::shared::Edge;
use crate::row::edge_from_row;
use crate::row::ColumnSource;
use crate::row::RowError;
use crate::row::SqlValue;

/// An `edges` row as its `id` and its `Edge`; a row whose `id` is not an integer is `RowError::WrongType`.
pub(in crate::database) fn id_and_edge<R: ColumnSource + ?Sized>(row: &R) -> Result<(i64, Edge), RowError> {
    let id = match row.column("id") {
        Some(SqlValue::Integer(id)) => *id,
        found => {
            return Err(RowError::WrongType {
                column: "id",
                expected: "integer",
                found: found.cloned().unwrap_or(SqlValue::Null),
            })
        }
    };
    Ok((id, edge_from_row(row)?))
}
