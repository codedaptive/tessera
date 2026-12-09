//! `OpenProjects::with_open_hook`.

use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// This table, telling `hook` the canonical root of each project before `open` or `open_in` opens a root the
    /// table does not hold in the server's own data folder (not for one it already holds there, and never for a
    /// row in another folder). The hook runs outside the table's lock, so a slow hook holds up only the call that
    /// opens that root; the server's hook asks the index builder to catch up a stale layer.
    pub fn with_open_hook(self, hook: Arc<dyn Fn(&Path) + Send + Sync>) -> OpenProjects {
        OpenProjects {
            open_hook: Some(hook),
            ..self
        }
    }
}
