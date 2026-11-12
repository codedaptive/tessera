//! `delete_rows_of_file`: inside a write transaction, remove everything a file contributed.

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::text_in_chunks;

/// Delete the file at `path` and everything that hangs off its nodes, on `rows` (the caller's transaction): edges
/// from or to them, references from them, the nodes and their BM25 counts (`search_lengths`, `search_terms`), the
/// file record. The fork gets the same from `ON DELETE CASCADE`, which PersistenceKit cannot declare. Deleting the
/// file record also removes the file's `synthesis_inputs` row, by that table's own `ON DELETE CASCADE`. Returns the
/// number of nodes deleted; a path with nothing stored deletes nothing and returns 0. `Store::delete_file_rows` and
/// `Store::replace_file_rows` run it.
pub(in crate::database) fn delete_rows_of_file(
    rows: &dyn RowStore,
    path: &str,
) -> Result<usize, StoreError> {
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
    for table in ["search_lengths", "search_terms"] {
        rows.delete(table, &text_eq(table, "file_path", path))
            .map_err(StoreError::Kit)?;
    }
    let deleted = rows
        .delete("nodes", &text_eq("nodes", "file_path", path))
        .map_err(StoreError::Kit)?;
    rows.delete("files", &text_eq("files", "path", path))
        .map_err(StoreError::Kit)?;
    Ok(deleted)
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
            Some(TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect())
}
