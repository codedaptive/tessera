//! An enum body under the enum's scope: members split by name, everything else visited (tree-sitter.ts:3011-3037).

use crate::extract::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A Java or Kotlin constant with a `class_body` of its own (`PLUS { int apply() {…} }`) declares those
    /// members under the constant, the first member the entry created.
    pub(crate) fn walk_enum_body(&mut self, body: Node) {
        let member_types = self.extractor.enum_member_types();
        let mut cursor = body.walk();
        for child in body.named_children(&mut cursor) {
            if !member_types.contains(&child.kind()) {
                self.visit_node(child);
                continue;
            }
            let Some(member) = self.extract_enum_members(child) else {
                continue;
            };
            let mut entry_cursor = child.walk();
            let entry_body = child
                .named_children(&mut entry_cursor)
                .find(|c| c.kind() == "class_body");
            if let Some(entry_body) = entry_body {
                self.push_scope(self.result.nodes[member].id.clone());
                self.visit_named_children(entry_body);
                self.pop_scope();
            }
        }
    }
}
