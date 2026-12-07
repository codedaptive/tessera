//! `query_mapped`: run a Kit query and convert each row to a shared type.

use persistence_kit::{OrderClause, RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::row::KitRow;
use crate::row::RowError;

/// The rows of `table` matching `predicate` (every row for `None`), in `order`, at most `limit`, each read as a
/// `KitRow` and converted by `map` (a `*_from_row` function). A row that does not convert fails the whole call: the
/// store wrote every row, so one that does not read back is corruption, not data to skip.
pub(in crate::database) fn query_mapped<T>(
    rows: &dyn RowStore,
    table: &str,
    predicate: Option<&StoragePredicate>,
    order: &[OrderClause],
    limit: Option<usize>,
    map: fn(&KitRow) -> Result<T, RowError>,
) -> Result<Vec<T>, StoreError> {
    let read = rows
        .query(table, predicate, order, limit, None)
        .map_err(StoreError::Kit)?;
    let mut mapped = Vec::with_capacity(read.len());
    for row in read {
        let row = KitRow::from_kit(row).map_err(StoreError::Row)?;
        mapped.push(map(&row).map_err(StoreError::Row)?);
    }
    Ok(mapped)
}
