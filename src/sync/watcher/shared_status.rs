//! `SharedStatus`: what the watcher's thread tells its handle.

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

/// Written by the worker thread, read by `FileWatcher`.
#[derive(Debug, Default)]
pub(super) struct SharedStatus {
    /// True from a successful start until the worker thread exits.
    pub(super) running: AtomicBool,
    /// The degrade reason once watching has degraded; kept after the worker exits, so `degraded_reason` still says.
    pub(super) degraded: Mutex<Option<String>>,
}
