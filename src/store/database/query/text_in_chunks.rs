//! `text_in_chunks`: `column IN (...)` predicates over many values, chunked under SQLite's parameter limit.

use persistence_kit::{Column, StoragePredicate, TypedValue};

/// The most values one `IN` binds. SQLite (3.39, as the Kit links it) allows 32,766 parameters per statement; the
/// rest of the margin leaves room for the other terms a predicate binds.
pub(in crate::store::database) const IN_CHUNK: usize = 30_000;

/// One `table.column IN (...)` per chunk of at most `IN_CHUNK` of `values`, after dropping repeats. No values give
/// no predicates.
pub(in crate::store::database) fn text_in_chunks(
    table: &str,
    column: &str,
    values: &[&str],
) -> Vec<StoragePredicate> {
    let mut unique: Vec<&str> = values.to_vec();
    unique.sort_unstable();
    unique.dedup();
    unique
        .chunks(IN_CHUNK)
        .map(|chunk| {
            let values = chunk
                .iter()
                .map(|v| TypedValue::Text(v.to_string()))
                .collect();
            StoragePredicate::In(Column::new(table, column), values)
        })
        .collect()
}
