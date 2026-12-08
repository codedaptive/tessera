//! `OpenProjects::with_release_hook_in`.

use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// This table, telling `hook` the canonical root and folder key (None: the server's own data folder;
    /// Some(name): another) of each row it lets go of: closed for being idle (`close_idle`), at shutdown
    /// (`close_all`), or on a client's request (`release`, `release_in`, which tell it whether or not the table
    /// held the row, since what the hook lets go of may hold it beyond the table). The hook runs outside the
    /// table's lock, after the table's reference to the project has been dropped.
    pub fn with_release_hook_in(
        self,
        hook: Arc<dyn Fn(&Path, Option<&str>) + Send + Sync>,
    ) -> OpenProjects {
        OpenProjects {
            release_hook: Some(hook),
            ..self
        }
    }
}
