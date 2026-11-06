//! `query_mapped`: run a Kit query and convert each row to a shared type.

use std::collections::BTreeMap;

use persistence_kit::{OrderClause, RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::row::sql_row;
use crate::row::RowError;
use crate::row::SqlValue;

/// The rows of `table` matching `predicate` (every row for `None`), in `order`, at most `limit`, each converted by
/// `map` (a `*_from_row` function). A row that does not convert fails the whole call: the store wrote every row,
/// so one that does not read back is corruption, not data to skip.
pub(in crate::store::database) fn query_mapped<T>(
    rows: &dyn RowStore,
    table: &str,
    predicate: Option<&StoragePredicate>,
    order: &[OrderClause],
    limit: Option<usize>,
    map: fn(&BTreeMap<String, SqlValue>) -> Result<T, RowError>,
) -> Result<Vec<T>, StoreError> {
    rows.query(table, predicate, order, limit, None)
        .map_err(StoreError::Kit)?
        .into_iter()
        .map(|row| {
            let row = sql_row(row).map_err(StoreError::Row)?;
            map(&row).map_err(StoreError::Row)
        })
        .collect()
}
