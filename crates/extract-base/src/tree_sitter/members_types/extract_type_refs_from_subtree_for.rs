//! The common type walker emits only type_identifier leaves, including repeated explicit passes.

use super::{super::ExtractorContext, is_builtin_type::is_builtin_type};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_type_refs_from_subtree_for(&mut self, node: Node, owner_id: &str) {
        stack_guard!();
        if node.kind() == "type_identifier" {
            let name = self.walk_source().node_text(node);
            if !is_builtin_type(name) {
                self.emit_type_ref(name, node, owner_id);
            }
            return;
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.extract_type_refs_from_subtree_for(child, owner_id);
        }
    }
}
