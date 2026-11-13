//! `FileWrites`: writing a batch of rows, and replacing or deleting a file's rows.

use crate::database::base::store_error::StoreError;
use crate::database::writes::{BatchReport, ReplaceReport, StoreBatch};

/// The file-row writes a writer makes: a batch, a sync's replace of files' rows, and a file's delete. On a single
/// layer each method answers as the `Store` method of the same name.
pub trait FileWrites {
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError>;
    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError>;
    fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError>;
}
