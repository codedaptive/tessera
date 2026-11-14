//! `ShadowedReads::hides_node`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// Whether the base node `id` is hidden by its path, and with it its edges and references.
    pub(in crate::database) fn hides_node(&self, id: &str) -> bool {
        self.node_ids.contains(id)
    }
}
