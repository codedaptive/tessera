//! `measure_pending`: how many source files the open project's index has not caught up with.

use ::repo_state::changes_since_index;

use super::measure_pending_with::measure_pending_with;
use crate::project::IndexedProject;

/// The served count: `measure_pending_with` over `changes_since_index`, the shared bounded measurement.
pub fn measure_pending(project: &IndexedProject) -> Option<usize> {
    measure_pending_with(project, changes_since_index)
}
