//! `measure_pending`: how many source files the open project's index has not caught up with.

use ::repo_state::count_changes_since_index;

use super::measure_pending_with::measure_pending_with;
use crate::project::IndexedProject;

/// The served count: `measure_pending_with` over `count_changes_since_index`, counted inline on the caller's thread
/// and the project's open store, with no worker, deadline or slot, under the scan settings of the project's
/// `codegraph.json`, as the sync's. `None` when the index does not read complete (rule 56) or the measurement fails.
pub fn measure_pending(project: &IndexedProject) -> Option<usize> {
    measure_pending_with(project, count_changes_since_index)
}
