//! `SharedStatus`: what the watcher's thread tells its handle.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use crate::extract::ScopeIgnore;

/// Written by the worker thread, read by `FileWatcher`.
#[derive(Default)]
pub(super) struct SharedStatus {
    /// True from a successful start until the worker thread exits.
    pub(super) running: AtomicBool,
    /// The degrade reason once watching has degraded; kept after the worker exits, so `degraded_reason` still says.
    pub(super) degraded: Mutex<Option<String>>,
    /// The scope matcher the watcher filters by now, replaced each time a scope file rebuilds it.
    pub(super) scope: Mutex<Option<Arc<ScopeIgnore>>>,
}
