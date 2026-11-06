//! `OpenProjects::new`.

use super::{OpenProjects, ProjectOpener, ProjectTable};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

impl OpenProjects {
    /// An empty table that opens projects with `opener` and closes one unused for `idle` (None: never), with no
    /// release hook (`with_release_hook` adds one).
    pub fn new(opener: ProjectOpener, idle: Option<Duration>) -> OpenProjects {
        OpenProjects {
            opener,
            idle,
            table: Mutex::new(ProjectTable::default()),
            changed: Condvar::new(),
            release_hook: None,
        }
    }
}
