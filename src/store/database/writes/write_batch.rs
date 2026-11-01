//! `Store::write_batch`: write nodes, edges, references and file records in one transaction.

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::writes::batch_report::BatchReport;
use crate::store::database::writes::store_batch::StoreBatch;
use crate::store::database::writes::write_rows::write_rows;

impl Store {
    /// Write `batch` in one transaction: all of it or, on an error, none of it. The builder writes one file's
    /// extraction per batch, which keeps each hold on SQLite's write lock short for readers (design note, section
    /// 6). Nodes replace a stored id; edges keep a stored duplicate; references are stored pending; file records
    /// replace a stored path (`write_rows`). The batch does not delete a file's earlier rows: `delete_file_rows`
    /// does that first, or `replace_file_rows` does both in one transaction.
    pub fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        self.write_transaction(|rows| write_rows(rows, batch))
    }
}
