//! `ShadowedReads::replaced`.

use ::shared::Node;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    /// The base nodes whose row an overlay node of the same id replaces; their edges and references stay.
    pub(in crate::database) fn replaced(&self) -> &[Node] {
        &self.replaced
    }
}
