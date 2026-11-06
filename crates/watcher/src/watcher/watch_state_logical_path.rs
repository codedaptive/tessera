//! `WatchState::logical_path`: an event's path as reached from the root.

use std::path::{Path, PathBuf};

use super::watch_state::WatchState;

impl WatchState {
    /// The path below the root an OS path stands for. Most arrive below the root already; a recursive stream on a
    /// linked folder reports the link target's real paths, which are mapped back through that link (the longest
    /// real folder wins, for nested links). `None` for a path outside both.
    pub(super) fn logical_path(&self, path: &Path) -> Option<PathBuf> {
        if path.starts_with(&self.root) {
            return Some(path.to_path_buf());
        }
        self.watched
            .iter()
            .filter(|(_, real)| path.starts_with(real))
            .max_by_key(|(_, real)| real.as_os_str().len())
            .and_then(|(logical, real)| path.strip_prefix(real).ok().map(|rest| logical.join(rest)))
    }
}
