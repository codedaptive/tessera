//! `Store::write_batch`: write nodes, edges, references and file records in one transaction.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::write_rows::write_rows;
use crate::database::layered::FileWrites;

impl Store {
    /// Write `batch` in one transaction: all of it or, on an error, none of it. The builder writes one file's
    /// extraction per batch, which keeps each hold on SQLite's write lock short for readers (design note, section
    /// 6). Nodes replace a stored id and add the segment vocabulary rows of their segmentable names; edges keep a stored duplicate;
    /// references are stored pending; file records replace a stored path (`write_rows`). The batch does not delete a file's earlier rows: `delete_file_rows`
    /// does that first, or `replace_file_rows` does both in one transaction.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`FileWrites for LayeredStore`).
    pub fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileWrites::write_batch(layer, batch);
        }
        self.write_transaction(|rows| write_rows(rows, batch))
    }
}
