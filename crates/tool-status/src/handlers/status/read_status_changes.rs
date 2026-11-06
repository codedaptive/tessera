//! `read_status_changes`: measure the working tree against an open project's index.

use std::path::Path;

use ::server_core::projects::ProjectHandle;
use ::store::Store;
use ::store::StoreError;
use ::repo_state::ChangesSinceIndexOptions;
use ::repo_state::PendingChangeCounts;
use ::tool_support::project::IndexedProject;

use super::change_counts::ChangeCounts;

/// Use the open project's root and reader so call arguments cannot redirect the measurement. Defaults leave
/// discovery and bounds to `::repo_state::changes_since_index`; no answer or an error means unknown changes,
/// not a failed status.
pub(super) fn read_status_changes(
    project: &IndexedProject,
    measure: impl FnOnce(
        &Path,
        &Store,
        &ChangesSinceIndexOptions<'_>,
    ) -> Result<Option<PendingChangeCounts>, StoreError>,
) -> Option<ChangeCounts> {
    match measure(
        ProjectHandle::root(project),
        project.graph().store(),
        &ChangesSinceIndexOptions::default(),
    ) {
        Ok(Some(counts)) => Some(ChangeCounts {
            added: counts.added,
            modified: counts.modified,
            removed: counts.removed,
        }),
        Ok(None) | Err(_) => None,
    }
}
