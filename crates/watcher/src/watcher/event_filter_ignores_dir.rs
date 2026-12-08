//! `EventFilter::ignores_dir`: whether a folder is outside the watch scope.

use super::event_filter::EventFilter;
use super::is_always_ignored::is_always_ignored;

impl EventFilter {
    /// The fork's `shouldIgnoreDir` for a root-relative folder: never the root itself; always `.git` and the data
    /// folders of the index kept in the settings' `index_folder`; otherwise the scope, asked with the folder form (a trailing `/`) so a folder-only rule such as
    /// `build/` matches.
    pub(super) fn ignores_dir(&self, rel: &str) -> bool {
        if rel.is_empty() {
            return false;
        }
        is_always_ignored(rel, &self.config.index_folder) || self.scope.ignores(&format!("{rel}/"))
    }
}
