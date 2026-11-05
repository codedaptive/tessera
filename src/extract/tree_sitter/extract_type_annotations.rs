//! Callable annotation references default to the active scope.

use super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_type_annotations(&mut self, node: Node) {
        if let Some(owner) = self.node_stack.last().cloned() {
            self.extract_type_annotations_for(node, &owner);
        }
    }
}
