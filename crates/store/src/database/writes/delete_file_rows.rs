//! `Store::delete_file_rows`: remove everything a file contributed, for a sync.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_rows_of_file::delete_rows_of_file;
use crate::database::layered::FileWrites;

impl Store {
    /// Delete the file at `path` and everything that hangs off its nodes, in one transaction: edges from or to them,
    /// references from them, the nodes and their BM25 counts, the file record (`delete_rows_of_file`). Returns the
    /// number of nodes deleted; a path with nothing stored deletes nothing and returns 0. A file that is written
    /// again right after is `Store::replace_file_rows`, which does both in one transaction.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`FileWrites for LayeredStore`).
    pub fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileWrites::delete_file_rows(layer, path);
        }
        self.write_transaction(|rows| delete_rows_of_file(rows, path))
    }
}
