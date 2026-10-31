//! `write_bundles`: write file bundles to the store in one transaction.

use super::FileBundle;
use crate::store::{BatchReport, Store, StoreBatch, StoreError};

/// Writes every bundle's nodes, edges, references and record through `Store::write_batch`, all in one transaction
/// (the fork's `storeFileBundle`, several files at a time when given several). One bundle is written from its own
/// rows; several are gathered into one batch first. Bundles with no record (`Skipped`, `ReadError`) add no file row.
pub fn write_bundles(store: &Store, bundles: &[FileBundle]) -> Result<BatchReport, StoreError> {
    if let [one] = bundles {
        return store.write_batch(&StoreBatch {
            nodes: &one.nodes,
            edges: &one.edges,
            references: &one.references,
            files: one.record.as_slice(),
        });
    }
    let nodes: Vec<_> = bundles.iter().flat_map(|b| b.nodes.iter().cloned()).collect();
    let edges: Vec<_> = bundles.iter().flat_map(|b| b.edges.iter().cloned()).collect();
    let references: Vec<_> = bundles.iter().flat_map(|b| b.references.iter().cloned()).collect();
    let files: Vec<_> = bundles.iter().filter_map(|b| b.record.clone()).collect();
    store.write_batch(&StoreBatch {
        nodes: &nodes,
        edges: &edges,
        references: &references,
        files: &files,
    })
}
