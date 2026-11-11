//! `upsert_changes_content`: whether an upsert would change index content, read before it runs.

use std::collections::BTreeMap;

use persistence_kit::{Column, RowStore, StoragePredicate, StorageResult, TypedValue};

use crate::database::base::is_content_table::is_content_table;
use crate::database::base::is_file_stat_column::is_file_stat_column;

/// Whether upserting `values` into `table` on `rows` changes index content; call it before the upsert. On `files`:
/// false only when a stored row with the same `path` exists and holds `values`, compared as `TypedValue`s, in
/// every column but the stat ones (`is_file_stat_column`); one primary-key read of the columns `values` names.
/// `values` are the row as the store writes it (`storage_values`), and the Kit reads a stored row back as the same
/// values, so an unchanged `errors` JSON text or `generated` flag compares equal. Values without a `path` cannot
/// be matched and count as a change. On any other table: whether it is a content table (`is_content_table`).
pub(in crate::database) fn upsert_changes_content(
    rows: &dyn RowStore,
    table: &str,
    values: &BTreeMap<String, TypedValue>,
) -> StorageResult<bool> {
    if table != "files" {
        return Ok(is_content_table(table));
    }
    let Some(path) = values.get("path") else {
        return Ok(true);
    };
    let columns: Vec<&str> = values.keys().map(String::as_str).collect();
    let by_path = StoragePredicate::Eq(Column::new("files", "path"), path.clone());
    let stored = rows.query_projected("files", &columns, Some(&by_path), &[], Some(1), None)?;
    let Some(stored) = stored.into_iter().next() else {
        return Ok(true);
    };
    Ok(values
        .iter()
        .filter(|(column, _)| !is_file_stat_column(column))
        .any(|(column, value)| stored.get(column) != Some(value)))
}
