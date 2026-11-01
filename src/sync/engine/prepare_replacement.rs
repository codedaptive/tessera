//! `prepare_replacement`: clear a file's old rows before its new bundle is written.

use super::incoming_edges::incoming_edges;
use super::reattach_edges::reattach_edges;
use super::replacement_report::ReplacementReport;
use crate::store::{Store, StoreError};
use crate::sync::FileBundle;

/// The fork's `storeExtractionResult` for a file a sync extracted again, before the write: reads the edges other
/// files have into the file's stored nodes, deletes every row the file had (`delete_file_rows`: nodes, their edges
/// both ways, their references, the record), and adds to `bundle` the edges moved onto the new nodes and the
/// references resurrected for the ones that could not be moved, so they are written in the same transaction as the
/// file's new rows. A file with nothing stored (a new one) deletes nothing and adds nothing. The delete runs even
/// for a file with no stored nodes, so a record left from before goes too when the new bundle has none to replace
/// it (the file became unreadable or stopped being text between the reconcile and the extraction).
///
/// The delete is its own transaction, before the bundle's write: a reader between the two sees the file absent,
/// not half-written. The store has no call that deletes and writes in one transaction.
pub(super) fn prepare_replacement(store: &Store, bundle: &mut FileBundle) -> Result<ReplacementReport, StoreError> {
    let (prior, incoming) = incoming_edges(store, &bundle.path)?;
    let nodes_removed = store.delete_file_rows(&bundle.path)?;
    let (edges, references) = reattach_edges(incoming, &prior, &bundle.nodes);
    let report = ReplacementReport {
        nodes_removed,
        edges_reattached: edges.len(),
        references_resurrected: references.len(),
    };
    bundle.edges.extend(edges);
    bundle.references.extend(references);
    Ok(report)
}
