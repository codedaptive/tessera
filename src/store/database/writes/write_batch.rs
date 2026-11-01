//! `Store::write_batch`: write nodes, edges, references and file records in one transaction.

use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::writes::batch_report::BatchReport;
use crate::store::database::writes::insert_edges::insert_edges;
use crate::store::database::writes::insert_nodes::insert_nodes;
use crate::store::database::writes::reference_values::reference_values;
use crate::store::database::writes::store_batch::StoreBatch;
use crate::store::row::{file_record_to_columns, storage_values};

impl Store {
    /// Write `batch` in one transaction: all of it or, on an error, none of it. The builder writes one file's
    /// extraction per batch, which keeps each hold on SQLite's write lock short for readers (design note, section
    /// 6). Nodes replace a stored id; edges keep a stored duplicate; references are stored pending; file records
    /// replace a stored path. The batch does not delete a file's earlier rows: `delete_file_rows` does that first.
    pub fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, StoreError> {
        self.write_transaction(|rows| {
            let mut report = BatchReport::default();
            insert_nodes(rows, batch.nodes, &mut report)?;
            insert_edges(rows, batch.edges, &mut report)?;
            for reference in batch.references {
                rows.insert("unresolved_refs", reference_values(reference)?)
                    .map_err(StoreError::Kit)?;
                report.references += 1;
            }
            for file in batch.files {
                let values = storage_values(file_record_to_columns(file).map_err(StoreError::Row)?);
                rows.upsert("files", values, &["path".to_string()])
                    .map_err(StoreError::Kit)?;
                report.files += 1;
            }
            Ok(report)
        })
    }
}
