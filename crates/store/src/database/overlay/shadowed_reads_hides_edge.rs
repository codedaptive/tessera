//! `ShadowedReads::hides_edge`.

use ::shared::Edge;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

impl ShadowedReads {
    /// Whether the base edge is hidden: an endpoint is hidden by its path, or its key is overridden.
    pub(in crate::database) fn hides_edge(&self, edge: &Edge) -> bool {
        self.hides_node(&edge.source)
            || self.hides_node(&edge.target)
            || self.edge_overrides.contains(&EdgeKey::from(edge))
    }
}
