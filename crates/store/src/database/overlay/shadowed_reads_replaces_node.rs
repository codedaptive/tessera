//! `ShadowedReads::replaces_node`.

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// Whether an overlay node replaces the row of the base node `id` (its edges and references stay).
    pub(in crate::database) fn replaces_node(&self, id: &str) -> bool {
        self.replaced_ids.contains(id)
    }
}
