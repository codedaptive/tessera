//! `ShadowedReads::nodes`.

use ::shared::Node;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// The base nodes hidden by their path, with their edges and references.
    pub(in crate::database) fn nodes(&self) -> &[Node] {
        &self.nodes
    }
}
