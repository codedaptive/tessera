//! `FileWrites for LayeredStore`: the file-row writes over a stack.

use std::sync::Arc;

use super::drop_merged_file::drop_merged_file;
use super::layered_store::LayeredStore;
use super::shadow_with_paths::shadow_with_paths;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileWrites;
use crate::database::writes::{BatchReport, ReplaceReport, StoreBatch};

/// Each write is one overlay transaction and answers what a single index answers after the same writes (design
/// D3): rows go into the overlay, a deleted base path is tombstoned, and the base is never written. Writes do not
/// check the pin (`write_shadow`).
impl FileWrites for LayeredStore {
    /// The batch's rows into the overlay (`write_merged_rows`).
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| write_merged_rows(rows, &*self.base, &shadow, batch))
    }

    /// Each path dropped from the merged view in the order given (`drop_merged_file`; a path the batch holds a
    /// `files` row for is not tombstoned), then the batch written; `deleted_nodes` counts the merged nodes the
    /// paths had. A path given twice deletes nothing the second time, as in a single index.
    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
        let mut shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let mut deleted_nodes = 0;
            for path in paths {
                let held = batch.files.iter().any(|file| file.path == *path);
                deleted_nodes += drop_merged_file(rows, &*self.base, &shadow, path, held)?;
                shadow = Arc::new(shadow_with_paths(&*self.base, &shadow, &[path])?);
            }
            let written = write_merged_rows(rows, &*self.base, &shadow, batch)?;
            Ok(ReplaceReport { deleted_nodes, written })
        })
    }

    /// The path dropped from the merged view (`drop_merged_file`, tombstoned); the merged nodes it had.
    fn delete_file_rows(&self, path: &str) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| drop_merged_file(rows, &*self.base, &shadow, path, false))
    }
}
