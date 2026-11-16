//! `segmentable_names_after`: one page of distinct segmentable node names, for the vocabulary heal.

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::query::ascending::ascending;
use crate::database::query::text_column::text_column;
use crate::database::segment_vocab::segmentable_kind_filter::segmentable_kind_filter;
use crate::row::sql_row;

/// The distinct names, in name order, of at most `limit` nodes of a segmentable kind (`segmentable_kind_filter`)
/// whose name sorts after `after` (every name for `None`). The fork pages `SELECT DISTINCT name ... ORDER BY name
/// LIMIT ? OFFSET ?` (queries.ts:1134); the Kit has no `DISTINCT`, so this pages by key instead: node rows ordered
/// by name, which `idx_nodes_name` serves, with equal names next to each other folded into one. A page may hold
/// fewer distinct names than `limit`; calling again after its last name skips that name's remaining rows, so every
/// distinct name comes in exactly one page, and an empty page means there are no more.
pub(in crate::database) fn segmentable_names_after(
    rows: &dyn RowStore,
    after: Option<&str>,
    limit: usize,
) -> Result<Vec<String>, StoreError> {
    let mut terms = vec![segmentable_kind_filter()];
    if let Some(after) = after {
        terms.push(StoragePredicate::Gt(Column::new("nodes", "name"), TypedValue::Text(after.to_string())));
    }
    let predicate = StoragePredicate::And(terms);
    let found = rows
        .query_projected("nodes", &["name"], Some(&predicate), &ascending("nodes", &["name"]), Some(limit), None)
        .map_err(StoreError::Kit)?;
    let mut names: Vec<String> = Vec::new();
    for row in found {
        let row = sql_row(row).map_err(StoreError::Row)?;
        let name = text_column(&row, "name")?;
        if names.last().map(String::as_str) != Some(name) {
            names.push(name.to_string());
        }
    }
    Ok(names)
}
