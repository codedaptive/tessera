//! Chunked edge persistence (fork 4fdda779, callback-synthesizer.ts:5712-5719).

use crate::shared::Edge;
use crate::store::{Store, StoreBatch, StoreError};

/// Write batches of 2000; return the input count, including store-ignored duplicates (4fdda779).
pub fn write_synthesized_edges(store: &Store, edges: &[Edge]) -> Result<usize, StoreError> {
    for chunk in edges.chunks(2000) {
        store.write_batch(&StoreBatch {
            edges: chunk,
            ..StoreBatch::default()
        })?;
    }
    Ok(edges.len())
}
