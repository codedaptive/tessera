//! A Pascal `var` section's variables (tree-sitter.ts:9005-9018).

use super::super::{ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// One variable node per named `declVar` of a `declVars` section.
    pub(crate) fn extract_pascal_vars(&mut self, node: Node) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.kind() != "declVar" {
                continue;
            }
            if let Some(name) = child.child_by_field_name("name") {
                let name = self.walk_source().node_text(name);
                self.create_node(NodeKind::Variable, name, child, NodeExtra::default());
            }
        }
    }
}
