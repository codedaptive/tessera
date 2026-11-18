//! Local object owners are not cross-scope value targets, and data expressions keep the enclosing owner.

use super::{docstring_for, initializer_signature, ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_local_object(&mut self, node: Node) -> bool {
        let Some(name) = node.child_by_field_name("name").filter(|n| n.kind() == "identifier") else { return false; };
        let Some(object) = node.child_by_field_name("value").and_then(|v| self.owned_object_value(v)) else { return false; };
        let kind = if node.parent().is_some_and(|p| self.extractor.metadata().is_const_in(p, &self.walk_source())) { NodeKind::Constant } else { NodeKind::Variable };
        let Some(index) = self.create_node_with_target(kind, &self.walk_source().node_text(name).to_string(), node, NodeExtra {
            docstring: docstring_for(node, self),
            signature: Some(initializer_signature(self.walk_source().node_text(object))),
            is_exported: Some(false), ..Default::default()
        }, false) else { return false; };
        let owner = self.result.nodes[index].id.clone();
        self.extract_variable_type_annotation_for(node, &owner);
        self.extract_object_members(object, &owner, false, false);
        true
    }
}
