//! `missing_symbols_count`: how many of a store's own `files` rows the fork's `getIndexHealth` lists.
//!
//! The rule is `::shared::missing_symbols`, applied to each decoded row; only candidate rows are decoded. The SQL
//! prefilter (`node_count = 0 OR errors IS NOT NULL`) drops no row the rule marks: a row with nodes and NULL
//! `errors` decodes with no errors, and the rule gives `None` for a file with nodes and no `parse_error`. A row whose `errors` is `[]` or not a
//! JSON list passes the prefilter and decodes as no errors (`row/file_record_from_row.rs`), so the rule, not the
//! prefilter, decides it.
//! No sibling test: it needs a real store. Its value is proved by the ZITs in `layered/store_file_reads_tests.rs` and
//! `overlay/store_failed_parse_count_at_tests.rs`.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::row::file_record_from_row;

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), how many
/// `::shared::missing_symbols` marks. Reads this store's file, never routing through `Store::layer`.
pub(in crate::database) fn missing_symbols_count(
    store: &Store,
    paths: Option<StoragePredicate>,
) -> Result<usize, StoreError> {
    let predicate = match paths {
        Some(paths) => StoragePredicate::And(vec![candidates(), paths]),
        None => candidates(),
    };
    let rows = store.rows();
    let files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    Ok(files.iter().filter(|file| ::shared::missing_symbols(file).is_some()).count())
}

/// `files.node_count = 0 OR files.errors IS NOT NULL`: every row the rule can mark.
fn candidates() -> StoragePredicate {
    StoragePredicate::Or(vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ])
}
