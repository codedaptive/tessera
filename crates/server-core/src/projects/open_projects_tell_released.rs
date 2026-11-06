//! `OpenProjects::tell_released`.

use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    /// Tells the release hook, if the table has one, each of `roots` in order. Called without the table's lock.
    pub(super) fn tell_released(&self, roots: &[PathBuf]) {
        if let Some(hook) = &self.release_hook {
            for root in roots {
                hook(root);
            }
        }
    }
}
