//! `WatchState::handle_path`: one changed path from an event.

use std::path::Path;
use std::time::Instant;

use super::is_scope_file::GIT_INFO_EXCLUDE;
use super::relative_path::relative_path;
use super::watch_state::WatchState;

impl WatchState {
    /// The fork's `handleDirEvent`. A watched folder's own path (the root, a linked folder) arms a gone check, and
    /// the root also a tree refresh. Churn under an ignored folder is dropped before any file-system call (except
    /// `.git/info/exclude`, a scope file). An existing folder needs a tree refresh only when it is new or its link
    /// now leads elsewhere; a known folder that is gone needs one too. Everything else is a file: `handle_change`.
    pub(super) fn handle_path(&mut self, path: &Path, created: bool, now: Instant) {
        let Some(full) = self.logical_path(path) else { return };
        if full == self.root || self.watched.contains_key(&full) {
            self.arm_gone_check(&full, now);
        }
        let rel = relative_path(&self.root, &full);
        if rel.is_empty() {
            self.schedule_tree_refresh(now);
            return;
        }
        let parent = rel.rsplit_once('/').map_or("", |(dir, _)| dir);
        if rel != GIT_INFO_EXCLUDE && self.filter.ignores_dir(parent) {
            return;
        }
        if full.is_dir() {
            if !self.filter.ignores_dir(&rel) && self.known_dirs.get(&full) != std::fs::canonicalize(&full).ok().as_ref() {
                self.schedule_tree_refresh(now);
            }
            return;
        }
        if self.known_dirs.contains_key(&full) && !self.filter.ignores_dir(&rel) {
            self.schedule_tree_refresh(now);
        }
        self.handle_change(&rel, created, now);
    }
}
