//! `FileWrites for LayeredStore`: the file-row writes over a stack.

use std::sync::Arc;

use super::content_paths::content_paths;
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

    /// Each path dropped from the merged view in the order given (`drop_merged_file`), then the batch written;
    /// `deleted_nodes` counts the merged nodes the paths had. A path the batch holds a content `files` row for
    /// (`content_paths`) is not tombstoned: that row content-shadows it. Any other dropped path the base has rows at,
    /// or that is already shadowed, is tombstoned, so a same-hash `files` row the batch writes there is never a stat
    /// record (`stat_paths`): the base's nodes, edges and references at the path stay hidden, as a single index has
    /// none there after the same replace. A path given twice deletes nothing the second time, as in a single index.
    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, StoreError> {
        let mut shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let (content, _) = content_paths(&*self.base, batch)?;
            let mut deleted_nodes = 0;
            for path in paths {
                let held = content.contains(path);
                deleted_nodes += drop_merged_file(rows, &*self.base, &shadow, path, held)?;
                shadow = Arc::new(shadow_with_paths(&*self.base, &shadow, &[path], &[])?);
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
