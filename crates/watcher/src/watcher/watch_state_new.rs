//! `WatchState::new`: the state for a root, before any watch is installed.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::event_filter::EventFilter;
use super::max_dir_watches::max_dir_watches;
use super::pending_set::PendingSet;
use super::shared_status::SharedStatus;
use super::watch_state::WatchState;
use super::{ChangeSet, WatchOptions};

impl WatchState {
    /// `root` must be canonical. Builds the scope (the same rules as discovery) and publishes it to `shared`, and
    /// reads `CODEGRAPH_MAX_DIR_WATCHES`; the strategy follows the platform, where `notify` has a native recursive
    /// stream.
    pub(super) fn new(
        root: &Path,
        options: &WatchOptions,
        on_change: Box<dyn FnMut(ChangeSet) + Send>,
        shared: Arc<SharedStatus>,
    ) -> WatchState {
        // Bind the loader to this root, not its first result, so scope rebuilds can pick up config edits.
        // An injected source stays authoritative and live; it does not configure the builder's sync jobs.
        let source = options.scan_config.clone().unwrap_or_else(|| {
            let root = root.to_path_buf();
            Arc::new(move || crate::sync::project_index::project_scan_config(&root, None))
        });
        let filter = EventFilter::build(root, source);
        *shared.scope.lock().unwrap_or_else(|e| e.into_inner()) = Some(filter.scope.clone());
        WatchState {
            root: root.to_path_buf(),
            recursive: cfg!(any(target_os = "macos", windows)),
            filter,
            pending: PendingSet::default(),
            watcher: None,
            known_dirs: HashMap::new(),
            watched: HashMap::new(),
            max_watches: max_dir_watches(std::env::var("CODEGRAPH_MAX_DIR_WATCHES").ok().as_deref()),
            cap_warned: false,
            inotify_limit_warned: false,
            debounce: options.debounce,
            flush_at: None,
            tree_refresh_at: None,
            gone_checks: HashMap::new(),
            quiet_since: None,
            on_change,
            on_degraded: options.on_degraded.clone(),
            on_seen: options.on_seen.clone(),
            is_unchanged: options.is_unchanged.clone(),
            shared,
            stopped: false,
        }
    }
}
