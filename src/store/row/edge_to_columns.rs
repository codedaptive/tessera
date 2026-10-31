//! `edge_to_columns`: an `Edge` as the values of an `edges` row.

use super::row_error::RowError;
use super::sql_value::SqlValue;
use super::write::{json, optional_integer, optional_text, text};
use crate::shared::Edge;

/// The `edges` columns for `edge`, in the order of the fork's `INSERT OR IGNORE INTO edges (...)`. The row id is
/// left to SQLite (`AUTOINCREMENT`). The column is stored as `col`, and `metadata` as JSON text with its keys in
/// their order.
/// An error only when a JSON column cannot be encoded (`RowError::Unencodable`).
pub fn edge_to_columns(edge: &Edge) -> Result<Vec<(&'static str, SqlValue)>, RowError> {
    Ok(vec![
        ("source", text(&edge.source)),
        ("target", text(&edge.target)),
        ("kind", text(edge.kind.as_str())),
        ("metadata", json("metadata", edge.metadata.as_ref())?),
        ("line", optional_integer(edge.line)),
        ("col", optional_integer(edge.column)),
        (
            "provenance",
            optional_text(edge.provenance.map(|p| p.as_str())),
        ),
    ])
}
