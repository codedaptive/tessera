//! `remove_files`: take a sync's removed files out of the index, one transaction each.

use std::collections::HashSet;

use super::remove_tracked::remove_tracked;
use super::sync_run::SyncRun;
use crate::store::{StoreBatch, StoreError};
use crate::sync::SyncResult;

/// For each of `paths` in order, until the run is cancelled: reads the references to resurrect from the edges other
/// files have into it (`remove_tracked`, which leaves out sources in `rewritten`), then deletes every row of the
/// file and writes those references as pending in one `Store::replace_file_rows` transaction, so a crash or a
/// reader never sees the rows gone and the references missing. Counts the nodes deleted and the references written
/// into `result` and adds the path to `result.removed`. A store error ends the loop with that error; the files
/// removed before it stay removed.
pub(super) fn remove_files(
    run: &SyncRun,
    paths: Vec<String>,
    rewritten: &HashSet<String>,
    result: &mut SyncResult,
) -> Result<(), StoreError> {
    for path in paths {
        if run.cancelled() {
            break;
        }
        let references = remove_tracked(run.store, &path, rewritten)?;
        let batch = StoreBatch { references: &references, ..StoreBatch::default() };
        let report = run.store.replace_file_rows(&[path.as_str()], &batch)?;
        result.nodes_removed += report.deleted_nodes;
        result.references_resurrected += references.len();
        result.removed.push(path);
    }
    Ok(())
}
