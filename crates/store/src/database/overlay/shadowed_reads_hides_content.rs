//! `ShadowedReads::hides_content`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// Whether the base's nodes, edges and references at `path` are hidden: the path is shadowed and its overlay
    /// record is not a stat record.
    pub(in crate::database) fn hides_content(&self, path: &str) -> bool {
        self.hides_path(path) && !self.stat_paths.contains(path)
    }
}
