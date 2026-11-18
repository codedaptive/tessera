//! `write_rows`: inside a write transaction, write a batch's nodes, edges, references and file records.

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::insert_edges::insert_edges;
use crate::database::writes::insert_nodes::insert_nodes;
use crate::database::writes::reference_values::reference_values;
use crate::database::writes::store_batch::StoreBatch;
use crate::row::file_record_to_columns;
use crate::row::storage_values;

/// Write `batch` on `rows` (the caller's transaction): nodes replace a stored id, and a node of a segmentable kind
/// adds its name's segment vocabulary rows (`insert_nodes`); edges keep a stored duplicate;
/// references are stored pending; file records replace a stored path. `Store::write_batch`,
/// `Store::replace_file_rows` and `Store::persist_resolve_batch` run it.
pub(in crate::database) fn write_rows(
    rows: &dyn RowStore,
    batch: &StoreBatch,
) -> Result<BatchReport, StoreError> {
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
}
