//! `Store::last_indexed_at`: the most recent indexed file timestamp.

use persistence_kit::{Column, OrderClause};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::IndexLayer;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// The greatest file `indexed_at`, or `None` when no files are indexed (the fork's `getLastIndexedAt`).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`IndexLayer for LayeredStore`).
    pub fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return IndexLayer::last_indexed_at(layer);
        }
        // For this non-null integer column, descending order and one row give MAX through the Kit's projection
        // API. The existing indexed_at index serves that order without reading whole file records.
        let order = [OrderClause::descending(Column::new("files", "indexed_at"))];
        let found = self
            .rows()
            .query_projected("files", &["indexed_at"], None, &order, Some(1), None)
            .map_err(StoreError::Kit)?;
        found
            .into_iter()
            .next()
            .map(|row| {
                let row = sql_row(row).map_err(StoreError::Row)?;
                match row.get("indexed_at") {
                    Some(SqlValue::Integer(value)) => Ok(*value),
                    Some(other) => Err(StoreError::Row(RowError::WrongType {
                        column: "indexed_at",
                        expected: "integer",
                        found: other.clone(),
                    })),
                    None => Err(StoreError::Row(RowError::MissingColumn {
                        column: "indexed_at",
                    })),
                }
            })
            .transpose()
    }
}
