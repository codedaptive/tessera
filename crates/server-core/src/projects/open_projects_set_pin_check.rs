//! `OpenProjects::set_pin_check`.

use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

impl OpenProjects {
    /// Sets the check `close_idle` asks whether a canonical root is pinned; a pinned project is never closed for
    /// being idle, while `release` and `close_all` still close it. The fork's `projectRootPinned`
    /// (`src/mcp/tools.ts`), whose registry read the server's check makes. The check is set once: true the first
    /// time, false after, and the first check stays. With none set, no root is pinned.
    pub fn set_pin_check(&self, check: Arc<dyn Fn(&Path) -> bool + Send + Sync>) -> bool {
        self.pin_check.set(check).is_ok()
    }
}
