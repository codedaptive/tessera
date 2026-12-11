//! `Store::size_exceeded_paths`: the paths of the files stored with no symbols because they are over the size limit.

use ::shared::FileRecord;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::is_size_exceeded::is_size_exceeded;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;
use crate::database::query::query_mapped::query_mapped;
use crate::row::file_record_from_row;

impl Store {
    /// The paths of the files `is_size_exceeded` marks, sorted and without repeats. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads for LayeredStore`).
    pub fn size_exceeded_paths(&self) -> Result<Vec<String>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::size_exceeded_paths(layer);
        }
        let mut paths: Vec<String> = size_exceeded_rows(self)?.into_iter().map(|file| file.path).collect();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }
}

/// The `files` rows in `store`'s own file that `is_size_exceeded` marks. Only candidate rows are decoded: the SQL
/// prefilter (`node_count = 0 AND errors IS NOT NULL`) drops no row the rule marks, since the rule needs no nodes and
/// a `size_exceeded` entry, and a NULL `errors` decodes with no entries. A row whose `errors` is `[]` or not a JSON
/// list passes the prefilter and decodes as no errors (`row/file_record_from_row.rs`), so the rule rejects it.
fn size_exceeded_rows(store: &Store) -> Result<Vec<FileRecord>, StoreError> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("files", "node_count"), TypedValue::Int(0)),
        StoragePredicate::IsNotNull(Column::new("files", "errors")),
    ]);
    let rows = store.rows();
    let mut files = query_mapped(rows.as_ref(), "files", Some(&predicate), &[], None, file_record_from_row)?;
    files.retain(is_size_exceeded);
    Ok(files)
}
