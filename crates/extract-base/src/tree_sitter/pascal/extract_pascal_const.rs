//! A Pascal constant declaration (tree-sitter.ts:9201-9214).

use super::super::{ExtractorContext, NodeExtra};
use super::pascal_named_child;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A constant node whose signature is its `defaultValue` as written (`= 3`), when it has one.
    pub(crate) fn extract_pascal_const(&mut self, node: Node) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let name = self.walk_source().node_text(name);
        let signature = pascal_named_child(node, "defaultValue").map(|value| self.walk_source().node_text(value).to_string());
        self.create_node(NodeKind::Constant, name, node, NodeExtra { signature, ..NodeExtra::default() });
    }
}
