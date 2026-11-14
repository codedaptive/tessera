//! `measure_pending_with`: the pending count of an open project, over a supplied measurement.

use std::path::Path;

use ::repo_state::PendingChangeCounts;
use ::server_core::projects::ProjectHandle;
use ::source_files::ScanConfig;
use ::store::Store;
use ::store::StoreError;

use crate::project::IndexedProject;

/// The fork counts `getChangedFiles` (fork 4fdda779 checkpoint.ts:232-239): added + modified + removed. `measure`
/// gets the open project's root and store with the scan settings of the project's `codegraph.json` (the ones the
/// sync loads), so call arguments cannot redirect it; an error is `None`, printed `pending=unknown`.
pub(super) fn measure_pending_with(
    project: &IndexedProject,
    measure: impl FnOnce(&Path, &Store, &ScanConfig) -> Result<PendingChangeCounts, StoreError>,
) -> Option<usize> {
    let root = ProjectHandle::root(project);
    measure(root, project.graph().store(), &::source_files::load_scan_config(root))
        .ok()
        .map(|counts| counts.added + counts.modified + counts.removed)
}
