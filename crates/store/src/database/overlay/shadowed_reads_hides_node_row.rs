//! `ShadowedReads::hides_node_row`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// Whether the base row of node `id` is left out of the stack's node rows: hidden by its path, or replaced.
    pub(in crate::database) fn hides_node_row(&self, id: &str) -> bool {
        self.hides_node(id) || self.replaces_node(id)
    }
}
