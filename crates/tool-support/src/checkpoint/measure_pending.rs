//! `measure_pending`: how many source files the open project's index has not caught up with.

use ::repo_state::changes_since_index;
use ::repo_state::ChangesSinceIndexOptions;
use ::server_core::projects::ProjectHandle;

use crate::project::IndexedProject;

/// The fork counts `getChangedFiles` (checkpoint.ts:232-239): added + modified + removed. The open project's root
/// and store are measured with default options, so call arguments cannot redirect it; no answer or an error is
/// `None`, printed `pending=unknown`.
pub fn measure_pending(project: &IndexedProject) -> Option<usize> {
    match changes_since_index(
        ProjectHandle::root(project),
        project.graph().store(),
        &ChangesSinceIndexOptions::default(),
    ) {
        Ok(Some(counts)) => Some(counts.added + counts.modified + counts.removed),
        Ok(None) | Err(_) => None,
    }
}
