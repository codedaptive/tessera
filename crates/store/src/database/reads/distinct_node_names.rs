//! `Store::distinct_node_names`: every node name, once.

use std::collections::BTreeMap;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;
use crate::database::query::ascending::ascending;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// Every distinct node name, each once, in ascending byte order. It reads only the `name` column, in one query
    /// ordered by name, so SQLite walks the covering index `idx_nodes_name` and repeats arrive adjacent for `dedup`.
    /// Callers that need a set build one from it.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::distinct_node_names(layer);
        }
        let rows = self
            .rows()
            .query_projected("nodes", &["name"], None, &ascending("nodes", &["name"]), None, None)
            .map_err(StoreError::Kit)?;
        let mut names = rows
            .into_iter()
            .map(|row| text(&sql_row(row).map_err(StoreError::Row)?, "name"))
            .collect::<Result<Vec<String>, StoreError>>()?;
        names.dedup();
        Ok(names)
    }
}

/// The text in `column`; anything else is `RowError::WrongType` (`MissingColumn` when the query left it out).
fn text(row: &BTreeMap<String, SqlValue>, column: &'static str) -> Result<String, StoreError> {
    match row.get(column) {
        Some(SqlValue::Text(value)) => Ok(value.clone()),
        Some(other) => Err(StoreError::Row(RowError::WrongType {
            column,
            expected: "text",
            found: other.clone(),
        })),
        None => Err(StoreError::Row(RowError::MissingColumn { column })),
    }
}
