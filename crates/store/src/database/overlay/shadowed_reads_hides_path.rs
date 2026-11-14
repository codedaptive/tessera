//! `ShadowedReads::hides_path`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// Whether the base's rows at `path` are hidden.
    pub(in crate::database) fn hides_path(&self, path: &str) -> bool {
        self.paths.contains(path)
    }
}
