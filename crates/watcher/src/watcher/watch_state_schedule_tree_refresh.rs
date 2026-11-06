//! `WatchState::schedule_tree_refresh`: re-walk the folders shortly, once per burst.

use std::time::{Duration, Instant};

use super::watch_state::WatchState;

/// Folder events come in bursts (a `mkdir -p`, a checkout): one walk after the burst covers them all. Short, so a
/// new folder's watch is in place before most writes into it.
const TREE_REFRESH_DELAY: Duration = Duration::from_millis(50);

impl WatchState {
    /// Arms one tree refresh unless one is already armed; file edits never walk the tree.
    pub(super) fn schedule_tree_refresh(&mut self, now: Instant) {
        if self.tree_refresh_at.is_none() && !self.stopped {
            self.tree_refresh_at = Some(now + TREE_REFRESH_DELAY);
        }
    }
}
