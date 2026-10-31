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
    /// `root` must be canonical. Builds the scope (the same rules as discovery) and reads `CODEGRAPH_MAX_DIR_WATCHES`;
    /// the strategy follows the platform, where `notify` has a native recursive stream.
    pub(super) fn new(
        root: &Path,
        options: &WatchOptions,
        on_change: Box<dyn FnMut(ChangeSet) + Send>,
        shared: Arc<SharedStatus>,
    ) -> WatchState {
        WatchState {
            root: root.to_path_buf(),
            recursive: cfg!(any(target_os = "macos", windows)),
            filter: EventFilter::build(root, options.scan_config.clone()),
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
            shared,
            stopped: false,
        }
    }
}
