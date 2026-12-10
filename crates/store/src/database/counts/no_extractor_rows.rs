//! `no_extractor_rows`: the rows of a store's own `files` table that `is_no_extractor` marks. `no_extractor_count`
//! is how many there are; `no_extractor_counts_by_extension` tallies them by extension.
//!
//! Only candidate rows are decoded. The SQL prefilter (`node_count = 0 AND errors IS NOT NULL`) drops no row the
//! rule marks: the rule needs no nodes and a `no_extractor` entry, and a NULL `errors` decodes with no entries. A row
//! whose `errors` is `[]` or not a JSON list passes the prefilter and decodes as no errors
//! (`row/file_record_from_row.rs`), so the rule, not the prefilter, rejects it.
//! No sibling test: it needs a real store, so its ZITs are reached through `no_extractor_count_tests.rs`,
//! `no_extractor_counts_by_extension_tests.rs` and `overlay/store_failed_parse_count_at_tests.rs`.

use ::shared::FileRecord;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::is_no_extractor::is_no_extractor;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::row::file_record_from_row;

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), those `is_no_extractor`
/// marks. Reads this store's file, never routing through `Store::layer`.
pub(in crate::database) fn no_extractor_rows(
    store: &Store,
    paths: Option<StoragePredicate>,
) -> Result<Vec<FileRecord>, StoreError> {
    let mut clauses = vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ];
    clauses.extend(paths);
    let rows = store.rows();
    let predicate = StoragePredicate::And(clauses);
    let mut files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    files.retain(is_no_extractor);
    Ok(files)
}
