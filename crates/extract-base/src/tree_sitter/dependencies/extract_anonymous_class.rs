//! Anonymous construction bodies own their overriding methods (f2b04c92 tree-sitter.ts:6977-7041).

use super::{
    super::{ExtractorContext, NodeExtra},
    instantiation_target,
};
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_anonymous_class(&mut self, node: Node) -> bool {
        let Some(body) = (0..node.named_child_count())
            .filter_map(|i| node.named_child(i))
            .find(|n| matches!(n.kind(), "class_body" | "declaration_list"))
        else {
            return false;
        };
        let (name, syntax) = instantiation_target(node, &self.walk_source(), self.extractor.language())
            .unwrap_or_else(|| ("Object".into(), node));
        let (line, _) = self.position(self.layer.start_position(node).row, self.layer.start_byte(node));
        let Some(index) = self.create_node(
            NodeKind::Class,
            &format!("<{name}$anon@{line}>"),
            node,
            NodeExtra::default(),
        ) else {
            return true;
        };
        let id = self.result.nodes[index].id.clone();
        let (line, column) = self.position(self.layer.start_position(syntax).row, self.layer.start_byte(syntax));
        // The pinned anonymous-class branch writes its supertype's zero-based row, unlike ordinary refs.
        self.result.unresolved_references.push(bare_ref(
            &id,
            name,
            EdgeKind::Extends,
            line.saturating_sub(1),
            column,
        ));
        self.push_scope(id);
        let mut cursor = body.walk();
        for member in body.named_children(&mut cursor) {
            self.visit_node(member);
        }
        self.pop_scope();
        true
    }
}
