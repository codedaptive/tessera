//! A Pascal `uses` clause as one import node per unit (tree-sitter.ts:9171-9200).

use super::super::{ExtractorContext, NodeExtra};
use crate::is_js_whitespace;
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Each `moduleName` of the clause is an import node whose signature is the whole clause, trimmed as JavaScript
    /// trims, and an imports reference from the current scope at the unit's name.
    pub(crate) fn extract_pascal_uses(&mut self, node: Node) {
        let clause = self.walk_source().node_text(node).trim_matches(is_js_whitespace);
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.kind() != "moduleName" {
                continue;
            }
            let unit = self.walk_source().node_text(child);
            let extra = NodeExtra { signature: Some(clause.to_string()), ..NodeExtra::default() };
            self.create_node(NodeKind::Import, unit, child, extra);
            self.add_ref(unit.to_string(), EdgeKind::Imports, child);
        }
    }
}
