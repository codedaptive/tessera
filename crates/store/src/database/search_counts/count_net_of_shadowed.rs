//! `count_net_of_shadowed`: rows matching a predicate, less those of the shadowed files.

use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::database::query::text_in_chunks::text_in_chunks;

/// How many rows of `table` match `predicate` (`IsTrue`: every row) and have a `file_path` not in `shadowed`. The
/// whole count, then each chunk of the shadowed paths' count (`text_in_chunks`, which drops repeated paths)
/// subtracted: a row has one path, so the chunks' rows are disjoint and the difference is exact, and no statement
/// binds every path at once. The counts are separate reads, so a commit between them can make a chunk outnumber
/// what is left; the difference then stops at 0.
pub(in crate::database) fn count_net_of_shadowed(
    rows: &dyn RowStore,
    table: &str,
    predicate: &StoragePredicate,
    shadowed: &[&str],
) -> Result<u64, StoreError> {
    let count = |predicate: &StoragePredicate| {
        rows.count(table, Some(predicate)).map_err(StoreError::Kit)
    };
    let mut net = count(predicate)?;
    for chunk in text_in_chunks(table, "file_path", shadowed) {
        net = net.saturating_sub(count(&StoragePredicate::And(vec![predicate.clone(), chunk]))?);
    }
    Ok(u64::try_from(net).unwrap_or(u64::MAX))
}
