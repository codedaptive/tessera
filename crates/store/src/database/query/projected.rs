//! `projected`: the rows of a Kit query that reads only some columns, as `SqlValue`s.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::row::sql_row;
use crate::row::SqlValue;

/// The `columns` of the rows of `table` matching `predicate`, in no particular order, each through `sql_row`. A
/// row that does not convert fails the whole call, as in `query_mapped`.
pub(in crate::store::database) fn projected(
    rows: &dyn RowStore,
    table: &str,
    columns: &[&str],
    predicate: &StoragePredicate,
) -> Result<Vec<BTreeMap<String, SqlValue>>, StoreError> {
    rows.query_projected(table, columns, Some(predicate), &[], None, None)
        .map_err(StoreError::Kit)?
        .into_iter()
        .map(|row| sql_row(row).map_err(StoreError::Row))
        .collect()
}
