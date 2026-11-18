//! Python and Ruby bind only plain names; Python executes every right side under its selected owner.

use super::super::{
    docstring_for, initializer_signature, ExtractorContext, NodeExtra, WalkedSyntaxIds,
};
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_assignment_variable(&mut self, node: Node) -> WalkedSyntaxIds {
        let mut walked = WalkedSyntaxIds::new();
        let left = node
            .child_by_field_name("left")
            .or_else(|| node.named_child(0));
        let right = node
            .child_by_field_name("right")
            .or_else(|| node.named_child(1));
        let assigned = left
            .filter(|n| matches!(n.kind(), "identifier" | "constant"))
            .and_then(|left| {
                self.create_node(
                    if self.extractor.metadata().is_const_in(node, &self.walk_source()) {
                        NodeKind::Constant
                    } else {
                        NodeKind::Variable
                    },
                    &self.walk_source().node_text(left).to_string(),
                    node,
                    NodeExtra {
                        docstring: docstring_for(node, self),
                        signature: right
                            .map(|n| initializer_signature(self.walk_source().node_text(n))),
                        ..Default::default()
                    },
                )
            });
        if self.extractor.language() == Language::Python {
            if let Some(right) = right {
                let stack = self.node_stack.clone();
                if let Some(index) = assigned {
                    self.push_scope(self.result.nodes[index].id.clone());
                }
                self.visit_function_body(right, "");
                self.node_stack = stack;
                if assigned.is_some() {
                    walked.insert(right.id());
                }
            }
        }
        walked
    }
}
