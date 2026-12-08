//! `fallback_only_rows_count`: how many of a store's own `files` rows `is_fallback_only` marks.
//!
//! Only candidate rows are decoded. The SQL prefilter (`errors IS NOT NULL`) drops no row the rule marks: the rule
//! needs a `fallback_only` entry, and a NULL `errors` decodes with no entries. It has no `node_count` clause because a
//! fallback-walked file keeps its nodes, so the rule marks rows with and without nodes. A row whose `errors` is `[]`
//! or not a JSON list passes the prefilter and decodes as no errors (`row/file_record_from_row.rs`), so the rule, not
//! the prefilter, rejects it.
//! No sibling test: it needs a real store, so its ZITs are reached through `fallback_only_count_tests.rs`
//! (`Store::fallback_only_count`) and `overlay/store_failed_parse_count_at_tests.rs` (`fallback_only_count_at`).

use persistence_kit::{Column, StoragePredicate};

use super::is_fallback_only::is_fallback_only;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::query_mapped::query_mapped;
use crate::row::file_record_from_row;

/// Of the `files` rows in `store`'s own file that match `paths` (every row for `None`), how many `is_fallback_only`
/// marks. Reads this store's file, never routing through `Store::layer`.
pub(in crate::database) fn fallback_only_rows_count(
    store: &Store,
    paths: Option<StoragePredicate>,
) -> Result<usize, StoreError> {
    let mut clauses = vec![StoragePredicate::IsNotNull(Column::new("files", "errors"))];
    clauses.extend(paths);
    let rows = store.rows();
    let predicate = StoragePredicate::And(clauses);
    let files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    Ok(files.iter().filter(|file| is_fallback_only(file)).count())
}
