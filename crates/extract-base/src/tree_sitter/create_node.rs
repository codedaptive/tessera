//! Symbol creation for hooks and default dispatch, registering value targets as the pin does by default.

use super::{ExtractedNodeIndex, ExtractorContext, NodeExtra};
use crate::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Returns the index of the stored node so hooks can extend it without holding a mutable borrow across a walk.
    pub(crate) fn create_node(
        &mut self,
        kind: NodeKind,
        name: &str,
        syntax: Node,
        extra: NodeExtra,
    ) -> Option<ExtractedNodeIndex> {
        self.create_node_with_target(kind, name, syntax, extra, true)
    }
}
