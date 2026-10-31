//! `WatchOptions`: how a `FileWatcher` is set up.

use std::sync::Arc;
use std::time::Duration;

use crate::extract::ScanConfig;
use crate::sync::WatchProbe;

/// The fork's `WatchOptions`, without the sync callbacks: the watcher syncs nothing, it hands change sets on.
#[derive(Clone)]
pub struct WatchOptions {
    /// Quiet time after the last event before a burst of more than two paths is emitted (smaller bursts use the
    /// quick window). Default 2 s; `from_env` reads `CODEGRAPH_WATCH_DEBOUNCE_MS`.
    pub debounce: Duration,
    /// The project's scan settings (its `codegraph.json`), loaded at start and again whenever `codegraph.json` or
    /// another scope file changes. Default: the zero-config settings.
    pub scan_config: Arc<dyn Fn() -> ScanConfig + Send + Sync>,
    /// Called once, with the fork's actionable text, when live watching degrades for good (watch resources
    /// exhausted, the project folder gone), so a host can tell the user the index no longer follows edits.
    pub on_degraded: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    /// The inputs of `watch_disabled_reason`; the default reads the process.
    pub probe: WatchProbe,
}
