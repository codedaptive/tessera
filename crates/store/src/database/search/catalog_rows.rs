//! `catalog_rows`: `nodes` rows as `CatalogNode`s, in row order.

use persistence_kit::{Column, OrderClause, RowStore, StoragePredicate};

use crate::store::database::base::store_error::StoreError;
use crate::store::database::search::catalog_node::CatalogNode;
use crate::store::row::{catalog_node_from_row, sql_row};

/// The columns the catalog reads. `rowid` is SQLite's own row key: the Kit quotes it as `"rowid"`, which SQLite
/// still resolves to the row key because `nodes` has no column of that name (`tests/store/kit_contract.rs`).
const CATALOG_COLUMNS: [&str; 7] = [
    "rowid",
    "id",
    "name",
    "qualified_name",
    "kind",
    "language",
    "file_path",
];

/// The `nodes` rows matching `predicate`, ordered by `rowid`, at most `limit`, with only the catalog columns read.
/// A row that does not convert fails the whole call, as in `query_mapped`.
pub(in crate::store::database) fn catalog_rows(
    rows: &dyn RowStore,
    predicate: &StoragePredicate,
    limit: Option<usize>,
) -> Result<Vec<CatalogNode>, StoreError> {
    let order = [OrderClause::ascending(Column::new("nodes", "rowid"))];
    rows.query_projected(
        "nodes",
        &CATALOG_COLUMNS,
        Some(predicate),
        &order,
        limit,
        None,
    )
    .map_err(StoreError::Kit)?
    .into_iter()
    .map(|row| {
        let row = sql_row(row).map_err(StoreError::Row)?;
        catalog_node_from_row(&row).map_err(StoreError::Row)
    })
    .collect()
}
