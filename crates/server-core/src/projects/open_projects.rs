//! The open-project table of one server.

use super::{ProjectOpener, ProjectTable};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

/// The projects a server holds open, shared by all its sessions (spec item 2). A project is opened on the
/// first call that needs it (`open`), kept while it is used, and closed once it has gone unused for the idle
/// timeout (`close_idle`, run by `spawn_idle_closer`) unless the pin check calls its root pinned
/// (`set_pin_check`), or when a client asks (`release`), pinned or not. There is no cap on how many are open:
/// the idle close is the only bound, as in the fork.
pub struct OpenProjects {
    pub(super) opener: ProjectOpener,
    /// None: never close a project for being idle.
    pub(super) idle: Option<Duration>,
    pub(super) table: Mutex<ProjectTable>,
    /// Signalled on every change to the table, so the idle closer re-reads its next deadline.
    pub(super) changed: Condvar,
    /// Told each root the table lets go of (`with_release_hook`); None: nobody is told.
    pub(super) release_hook: Option<Arc<dyn Fn(&Path) + Send + Sync>>,
    /// Says whether a canonical root is pinned, so the idle close keeps it (`set_pin_check`); unset: no root
    /// is pinned.
    pub(super) pin_check: OnceLock<Arc<dyn Fn(&Path) -> bool + Send + Sync>>,
}
