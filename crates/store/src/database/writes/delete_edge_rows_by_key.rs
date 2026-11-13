//! `delete_edge_rows_by_key`: inside a write transaction, delete edges by their unique key.

use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::query::text_eq::text_eq;
use crate::row::ABSENT_COORDINATE;

/// Delete the `edges` row each of `keys` names on `rows` (the caller's transaction), one `DELETE` per key in the
/// order given; the key-named twin of `delete_edge_rows`. Returns the rows removed: an unknown key removes nothing
/// and a repeated one counts once, since its second delete finds no row.
pub(in crate::database) fn delete_edge_rows_by_key(
    rows: &dyn RowStore,
    keys: &[EdgeKey],
) -> Result<usize, StoreError> {
    let mut removed = 0;
    for key in keys {
        removed += rows
            .delete("edges", &key_matches(key))
            .map_err(StoreError::Kit)?;
    }
    Ok(removed)
}

/// The `edges` row with `key`'s columns, with an absent coordinate as `edge_to_columns` stores it.
fn key_matches(key: &EdgeKey) -> StoragePredicate {
    StoragePredicate::And(vec![
        text_eq("edges", "source", &key.source),
        text_eq("edges", "target", &key.target),
        text_eq("edges", "kind", key.kind.as_str()),
        coordinate_eq("line", key.line),
        coordinate_eq("col", key.col),
    ])
}

/// `edges.column = value`, or `ABSENT_COORDINATE` for `None`.
fn coordinate_eq(column: &str, value: Option<u32>) -> StoragePredicate {
    StoragePredicate::Eq(
        Column::new("edges", column),
        TypedValue::Int(value.map_or(ABSENT_COORDINATE, i64::from)),
    )
}
