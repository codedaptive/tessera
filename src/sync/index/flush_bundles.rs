//! `flush_bundles`: write a build's waiting bundles and count what the store wrote.

use std::time::Instant;

use super::elapsed_ms::elapsed_ms;
use super::{write_bundles, FileBundle, IndexPhase, IndexProgress, IndexResult};
use crate::store::{Store, StoreError};

/// Writes what `buffer` holds in one transaction (nothing when it is empty), adds the store's row counts and the
/// write time to `result`, adds the files to `written`, empties `buffer`, and reports `Storing` with the files
/// written so far.
pub(in crate::sync) fn flush_bundles(
    store: &Store,
    buffer: &mut Vec<FileBundle>,
    result: &mut IndexResult,
    written: &mut usize,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<(), StoreError> {
    if buffer.is_empty() {
        return Ok(());
    }
    let began = Instant::now();
    let report = write_bundles(store, buffer)?;
    result.timings.write_ms += elapsed_ms(began.elapsed());
    result.nodes_created += report.nodes;
    result.edges_created += report.edges;
    result.references_stored += report.references;
    *written += buffer.len();
    buffer.clear();
    let total = result.files_discovered;
    progress(&IndexProgress {
        phase: IndexPhase::Storing,
        current: *written,
        total,
        current_file: None,
    });
    Ok(())
}
