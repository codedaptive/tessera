//! `insert_edges`: store edges, an edge already stored kept (the fork's `INSERT OR IGNORE`).

use persistence_kit::{RowStore, StorageError};

use crate::shared::Edge;
use crate::store::database::base::store_error::StoreError;
use crate::store::database::writes::batch_report::BatchReport;
use crate::store::row::{edge_to_columns, storage_values};

/// Insert each edge, counting into `report`. An edge the table's unique constraint already holds (same source,
/// target, kind, line and column) is counted in `duplicate_edges` and the stored one kept, as the fork's
/// `INSERT OR IGNORE` keeps the first. Inside the caller's transaction: a failed insert undoes only itself.
pub(in crate::store::database) fn insert_edges(
    rows: &dyn RowStore,
    edges: &[Edge],
    report: &mut BatchReport,
) -> Result<(), StoreError> {
    for edge in edges {
        let values = storage_values(edge_to_columns(edge).map_err(StoreError::Row)?);
        match rows.insert("edges", values) {
            Ok(_) => report.edges += 1,
            Err(StorageError::DuplicateKey { .. }) => report.duplicate_edges += 1,
            Err(err) => return Err(StoreError::Kit(err)),
        }
    }
    Ok(())
}
