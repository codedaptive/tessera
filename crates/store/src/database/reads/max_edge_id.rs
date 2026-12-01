//! `Store::max_edge_id`: the largest id among the stored edges.

use persistence_kit::{Column, OrderClause};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeWrites;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// The largest stored edge id, or 0 when no edges remain (the fork's `getMaxEdgeId`).
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the merged watermark (`EdgeWrites for
    /// LayeredStore`): a layered id in the space the handle's resolution-edge reads hand out.
    pub fn max_edge_id(&self) -> Result<i64, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return EdgeWrites::max_edge_id(layer);
        }
        // Descending primary-key order and a one-column, one-row projection implement MAX without raw SQL.
        // Read live rows, not the allocation sequence: deleting the highest edge changes this answer.
        let order = [OrderClause::descending(Column::new("edges", "id"))];
        let found = self
            .rows()
            .query_projected("edges", &["id"], None, &order, Some(1), None)
            .map_err(StoreError::Kit)?;
        let Some(row) = found.into_iter().next() else {
            return Ok(0);
        };
        let row = sql_row(row).map_err(StoreError::Row)?;
        match row.get("id") {
            Some(SqlValue::Integer(id)) => Ok(*id),
            found => Err(StoreError::Row(RowError::WrongType {
                column: "id",
                expected: "integer",
                found: found.cloned().unwrap_or(SqlValue::Null),
            })),
        }
    }
}
