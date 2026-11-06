//! `OpenProjects::with_release_hook`.

use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// This table, telling `hook` the canonical root of each project it lets go of: closed for being idle
    /// (`close_idle`), at shutdown (`close_all`), or on a client's request (`release`, which tells it whether or
    /// not the table held the root, since what the hook lets go of may hold it beyond the table). The hook runs
    /// outside the table's lock, after the table's reference to the project has been dropped; the server's hook
    /// releases the root from the index builder.
    pub fn with_release_hook(self, hook: Arc<dyn Fn(&Path) + Send + Sync>) -> OpenProjects {
        OpenProjects {
            release_hook: Some(hook),
            ..self
        }
    }
}
