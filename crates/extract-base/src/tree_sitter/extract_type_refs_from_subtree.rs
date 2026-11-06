//! Type references emitted from the active semantic scope.

use super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_type_refs_from_subtree(&mut self, node: Node) {
        if let Some(owner) = self.node_stack.last().cloned() {
            self.extract_type_refs_from_subtree_for(node, &owner);
        }
    }
}
