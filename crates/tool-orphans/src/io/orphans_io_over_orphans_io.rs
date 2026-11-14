//! `OrphansIo` for `OrphansIoOver`.

use super::OrphansIoOver;
use crate::orphans::{OrphansIo, SearchHits};
use tool_support::queries_shared::ChangedFile;

impl OrphansIo for OrphansIoOver<'_> {
    /// The file at the merge base, at its old path for a rename; a file git has no text for, or a failed read, is
    /// `None` (the fork's `git show` answering null).
    fn pre_image(&self, file: &ChangedFile) -> Option<String> {
        let path = file.old_path.as_deref().unwrap_or(&file.path);
        self.vcs.file_at_revision(self.root, &self.merge_base, path).ok().flatten()
    }

    /// The file's current text, read only when its real location is inside the root (fork
    /// `validatePathWithinRoot`): a path leading outside, a missing file or a failed read is `None`.
    fn source(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(graph::disk::path_within_root(self.root, path)?).ok()
    }

    /// The `search` closure's answer for `pattern` and `max_hits`, unchanged.
    fn search(&self, pattern: &str, max_hits: usize) -> Result<SearchHits, String> {
        (self.search)(pattern, max_hits)
    }
}
