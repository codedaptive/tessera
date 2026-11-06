//! `value_counts`: rows per value of a closed enum, without `GROUP BY`.

use persistence_kit::RowStore;

use crate::store::database::base::store_error::StoreError;
use crate::store::database::query::text_eq::text_eq;

/// `(value, rows)` for each of `values` that `table.column` holds at least once, in the order of `values`.
/// PersistenceKit has no `GROUP BY`, so this is one indexed `COUNT(*)` per value; the enums are closed and small.
pub(in crate::store::database) fn value_counts<E: Copy>(
    rows: &dyn RowStore,
    table: &str,
    column: &str,
    values: &[E],
    text: fn(E) -> &'static str,
) -> Result<Vec<(E, usize)>, StoreError> {
    let mut counts = Vec::new();
    for value in values {
        let predicate = text_eq(table, column, text(*value));
        let count = rows
            .count(table, Some(&predicate))
            .map_err(StoreError::Kit)?;
        if count > 0 {
            counts.push((*value, count));
        }
    }
    Ok(counts)
}
