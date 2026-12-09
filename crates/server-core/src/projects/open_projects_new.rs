//! `OpenProjects::new`.

use super::{OpenProjects, ProjectOpener, ProjectTable};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

impl OpenProjects {
    /// An empty table that opens projects from the server's own data folder with `opener` and closes one unused
    /// for `idle` (None: never), with no opener for other folders (`with_opener_in` adds one), no release hook
    /// (`with_release_hook_in` adds one), no open hook (`with_open_hook` adds one) and no pin check
    /// (`set_pin_check` sets one).
    pub fn new(opener: ProjectOpener, idle: Option<Duration>) -> OpenProjects {
        OpenProjects {
            opener,
            opener_in: None,
            idle,
            table: Mutex::new(ProjectTable::default()),
            changed: Condvar::new(),
            release_hook: None,
            open_hook: None,
            pin_check: OnceLock::new(),
        }
    }
}
