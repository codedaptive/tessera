//! `ShadowedReads::hides_path`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// Whether the base's file record at `path` is hidden: the overlay holds a record or a tombstone there. The
    /// base's content at a shadowed path is hidden only when `hides_content` says so.
    pub(in crate::database) fn hides_path(&self, path: &str) -> bool {
        self.paths.contains(path)
    }
}
