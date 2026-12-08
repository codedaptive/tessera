//! `OpenProjects::with_release_hook`.

use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// This table, telling `hook` the canonical root of each row it lets go of, whatever its data folder, as
    /// `with_release_hook_in` tells a hook the root and folder key.
    pub fn with_release_hook(self, hook: Arc<dyn Fn(&Path) + Send + Sync>) -> OpenProjects {
        self.with_release_hook_in(Arc::new(move |root: &Path, _: Option<&str>| hook(root)))
    }
}
