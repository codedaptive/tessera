//! Dart method wrappers carry their native signature as an unnamed child.

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_dart_type_refs(&mut self, node: Node, owner: &str) {
        let signature = if node.kind() == "method_signature" {
            node.named_children(&mut node.walk())
                .find(|n| {
                    matches!(
                        n.kind(),
                        "function_signature"
                            | "getter_signature"
                            | "setter_signature"
                            | "constructor_signature"
                            | "factory_constructor_signature"
                    )
                })
                .unwrap_or(node)
        } else {
            node
        };
        if signature.kind() != "redirecting_factory_constructor_signature" {
            self.extract_type_refs_from_subtree_for(signature, owner);
            return;
        }
        for child in signature.named_children(&mut signature.walk()) {
            if child.kind() != "type_identifier"
                || self.walk_source().node_text(child)
                    .trim_start_matches(['_', '$'])
                    .starts_with(|c: char| c.is_ascii_uppercase())
            {
                self.extract_type_refs_from_subtree_for(child, owner);
            }
        }
    }
}
