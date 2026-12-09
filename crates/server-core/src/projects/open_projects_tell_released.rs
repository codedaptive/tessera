//! `OpenProjects::tell_released`.

use super::OpenProjects;
use std::path::PathBuf;

impl OpenProjects {
    /// Tells the release hook, if the table has one, each of `rows` (canonical root and folder key) in order.
    /// Called without the table's lock.
    pub(super) fn tell_released(&self, rows: &[(PathBuf, Option<String>)]) {
        if let Some(hook) = &self.release_hook {
            for (root, folder) in rows {
                hook(root, folder.as_deref());
            }
        }
    }
}
