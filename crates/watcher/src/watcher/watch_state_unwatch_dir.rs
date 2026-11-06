//! `WatchState::unwatch_dir`: close and forget one folder's watch.

use std::path::Path;

use super::watch_state::WatchState;

impl WatchState {
    /// The fork's `unwatchDir`, for a folder that errored, vanished or left the scope; its pending gone check goes too.
    pub(super) fn unwatch_dir(&mut self, dir: &Path) {
        self.gone_checks.remove(dir);
        if self.watched.remove(dir).is_some() {
            if let Some(watcher) = self.watcher.as_mut() {
                let _ = watcher.unwatch(dir);
            }
        }
    }
}
