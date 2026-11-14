//! `ShadowedReads::hides_reference`.

use ::shared::UnresolvedReference;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::ReferenceKey;

impl ShadowedReads {
    /// Whether the base reference is hidden: it is from a node hidden by its path, or its key is overridden.
    pub(in crate::database) fn hides_reference(&self, reference: &UnresolvedReference) -> bool {
        self.hides_node(&reference.from_node_id)
            || self.reference_overrides.contains(&ReferenceKey::from(reference))
    }
}
