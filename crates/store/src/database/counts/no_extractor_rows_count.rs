//! `no_extractor_rows_count`: how many of a store's own `files` rows `is_no_extractor` marks.
//!
//! Only candidate rows are decoded. The SQL prefilter (`node_count = 0 AND errors IS NOT NULL`) drops no row the
//! rule marks: the rule needs no nodes and a `no_extractor` entry, and a NULL `errors` decodes with no entries. A row
//! whose `errors` is `[]` or not a JSON list passes the prefilter and decodes as no errors
//! (`row/file_record_from_row.rs`), so the rule, not the prefilter, rejects it.
//! No sibling test: it needs a real store, so its ZITs are reached through `no_extractor_count_tests.rs`
//! (`Store::no_extractor_count`) and `overlay/store_failed_parse_count_at_tests.rs` (`no_extractor_count_at`).

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::is_no_extractor::is_no_extractor;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::row::file_record_from_row;

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), how many `is_no_extractor`
/// marks. Reads this store's file, never routing through `Store::layer`.
pub(in crate::database) fn no_extractor_rows_count(
    store: &Store,
    paths: Option<StoragePredicate>,
) -> Result<usize, StoreError> {
    let mut clauses = vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ];
    clauses.extend(paths);
    let rows = store.rows();
    let predicate = StoragePredicate::And(clauses);
    let files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    Ok(files.iter().filter(|file| is_no_extractor(file)).count())
}
