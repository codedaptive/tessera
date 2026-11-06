//! `WatchSyncState::rearmed`: the watcher restarted after lock contention.

use super::watch_sync_state::WatchSyncState;

impl WatchSyncState {
    /// Auto-sync runs again and owes a full catch-up of what changed while it was off. The degrade reason stays (the
    /// whole-index stale banner) until that catch-up commits (see `finish`).
    pub(super) fn rearmed(&mut self) {
        self.stopped = false;
        self.degraded_by_lock = false;
        self.recovering = true;
        self.needs_full = true;
    }
}
