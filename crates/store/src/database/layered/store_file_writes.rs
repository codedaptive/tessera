//! `FileWrites for Store`: the file-row writes on a single layer.

use super::file_writes::FileWrites;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::{BatchReport, ReplaceReport, StoreBatch};

/// Each method calls the inherent method of the same name.
impl FileWrites for Store {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        Store::write_batch(self, batch)
    }

    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
        Store::replace_file_rows(self, paths, batch)
    }

    fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        Store::delete_file_rows(self, path)
    }
}
