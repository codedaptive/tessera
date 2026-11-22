//! `max_node_row_id`: the highest `row_id` stored in `nodes`.

use persistence_kit::{Column, OrderClause, RowStore, TypedValue};

use crate::database::base::store_error::StoreError;

/// The highest `nodes.row_id`, or 0 when the table has no row or its top row has none: one seek down the unique
/// index on `row_id`. SQLite gives a plain insert the rowid one above the highest, so this plus one is the rowid the
/// next insert gets while every row's `row_id` equals its rowid.
pub(in crate::database) fn max_node_row_id(rows: &dyn RowStore) -> Result<i64, StoreError> {
    let order = [OrderClause::descending(Column::new("nodes", "row_id"))];
    let top = rows
        .query_projected("nodes", &["row_id"], None, &order, Some(1), None)
        .map_err(StoreError::Kit)?;
    Ok(match top.first().and_then(|row| row.values.get("row_id")) {
        Some(TypedValue::Int(row_id)) => *row_id,
        _ => 0,
    })
}
