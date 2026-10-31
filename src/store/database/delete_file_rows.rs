//! `Store::delete_file_rows`: remove everything a file contributed, for a sync.

use persistence_kit::RowStore;

use super::in_transaction::in_transaction;
use super::store::Store;
use super::store_error::StoreError;
use super::text_eq::text_eq;
use super::text_in_chunks::text_in_chunks;

impl Store {
    /// Delete the file at `path` and everything that hangs off its nodes, in one transaction: edges from or to them,
    /// references from them, the nodes, the file record. The fork gets the same from `ON DELETE CASCADE`, which
    /// PersistenceKit cannot declare. Returns the number of nodes deleted; a path with nothing stored deletes
    /// nothing and returns 0.
    pub fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        self.require_writer()?;
        let rows = self.rows.as_ref();
        in_transaction(rows, || {
            let ids = node_ids_of_file(rows, path)?;
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            for (table, column) in [
                ("edges", "source"),
                ("edges", "target"),
                ("unresolved_refs", "from_node_id"),
            ] {
                for predicate in text_in_chunks(table, column, &ids) {
                    rows.delete(table, &predicate).map_err(StoreError::Kit)?;
                }
            }
            let deleted = rows
                .delete("nodes", &text_eq("nodes", "file_path", path))
                .map_err(StoreError::Kit)?;
            rows.delete("files", &text_eq("files", "path", path))
                .map_err(StoreError::Kit)?;
            Ok(deleted)
        })
    }
}

/// The ids of the nodes in `path`, read with only the `id` column.
fn node_ids_of_file(rows: &dyn RowStore, path: &str) -> Result<Vec<String>, StoreError> {
    let predicate = text_eq("nodes", "file_path", path);
    let found = rows
        .query_projected("nodes", &["id"], Some(&predicate), &[], None, None)
        .map_err(StoreError::Kit)?;
    Ok(found
        .into_iter()
        .filter_map(|row| match row.get("id") {
            Some(persistence_kit::TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect())
}
