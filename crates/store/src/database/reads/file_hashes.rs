//! `Store::file_hashes`: every file's path and content hash.

use std::collections::BTreeMap;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::layered::FileReads;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

impl Store {
    /// `(path, content_hash)` of every file, ordered by path, reading only those two columns: what a sync compares
    /// against the hashes on disk (the fork's `getStaleFiles` reads whole records for the same).
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn file_hashes(&self) -> Result<Vec<(String, String)>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::file_hashes(layer);
        }
        let order = ascending("files", &["path"]);
        let rows = self
            .rows()
            .query_projected("files", &["path", "content_hash"], None, &order, None, None)
            .map_err(StoreError::Kit)?;
        rows.into_iter()
            .map(|row| {
                let row = sql_row(row).map_err(StoreError::Row)?;
                Ok((text(&row, "path")?, text(&row, "content_hash")?))
            })
            .collect()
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
