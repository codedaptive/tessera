//! A Pascal property or field declaration (tree-sitter.ts:9026-9044).

use super::super::{ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A `declProp` becomes a property node and a `declField` a field node, each with the visibility the hooks read.
    pub(crate) fn extract_pascal_member(&mut self, node: Node) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let kind = if node.kind() == "declProp" { NodeKind::Property } else { NodeKind::Field };
        let visibility = self.extractor.metadata().visibility_in(node, &self.walk_source());
        let name = self.walk_source().node_text(name);
        self.create_node(kind, name, node, NodeExtra { visibility, ..NodeExtra::default() });
    }
}
