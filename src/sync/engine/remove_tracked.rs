//! `remove_tracked`: take a file that is gone out of the index.

use super::incoming_edges::incoming_edges;
use super::reattach_edges::reattach_edges;
use super::replacement_report::ReplacementReport;
use crate::store::{Store, StoreBatch, StoreError};

/// The fork's `removeTracked`: the edges other files have into the file at `path` go back to the references that
/// made them (their callers live in files this sync does not revisit, so this is their only chance to bind to
/// another definition, or to be parked until the symbol reappears), then every row of the file is deleted
/// (`delete_file_rows`) and the resurrected references are written as pending. An edge with no reference stamp is
/// dropped with its target.
pub(super) fn remove_tracked(store: &Store, path: &str) -> Result<ReplacementReport, StoreError> {
    let (prior, incoming) = incoming_edges(store, path)?;
    let nodes_removed = store.delete_file_rows(path)?;
    let (_, references) = reattach_edges(incoming, &prior, &[]);
    if !references.is_empty() {
        store.write_batch(&StoreBatch {
            references: &references,
            ..StoreBatch::default()
        })?;
    }
    Ok(ReplacementReport {
        nodes_removed,
        edges_reattached: 0,
        references_resurrected: references.len(),
    })
}
