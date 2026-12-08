//! `Store::replace_file_rows`: delete files' old rows and write their new ones in one transaction, for a sync.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_rows_of_file::delete_rows_of_file;
use crate::database::writes::replace_report::ReplaceReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::write_rows::write_rows;
use crate::database::layered::FileWrites;

impl Store {
    /// Delete every row of each file in `paths` (as `delete_file_rows`, in the order given), then write `batch` (as
    /// `write_batch`), all in one transaction: all of it or, on an error, none of it. A reader therefore sees each
    /// file either as it was or as the batch writes it, never absent or half-written in between, and the revision
    /// moves once. One path and its bundle is a sync's one-file replace; several paths and their bundles gathered
    /// in one batch is the per-batch replace (sync's `files_per_batch`); the advised bound is at most 200 files
    /// per batch, which `write_batch` does not enforce. `batch` may hold rows of files not in `paths` (a new file
    /// has nothing to delete), and a path with nothing stored deletes nothing.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`FileWrites for LayeredStore`).
    pub fn replace_file_rows(
        &self,
        paths: &[&str],
        batch: &StoreBatch,
    ) -> Result<ReplaceReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileWrites::replace_file_rows(layer, paths, batch);
        }
        self.write_transaction(|rows| {
            let mut deleted_nodes = 0;
            for path in paths {
                deleted_nodes += delete_rows_of_file(rows, path)?;
            }
            let written = write_rows(rows, batch)?;
            Ok(ReplaceReport {
                deleted_nodes,
                written,
            })
        })
    }
}
