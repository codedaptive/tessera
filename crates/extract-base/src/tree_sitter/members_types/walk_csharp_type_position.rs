//! Only type-position identifiers are references; tuple element binding names are excluded.

use super::{super::ExtractorContext, is_builtin_type::is_builtin_type};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn walk_csharp_type_position(&mut self, node: Node, owner: &str) {
        stack_guard!();
        match node.kind() {
            "predefined_type" => return,
            "identifier" | "qualified_name" => {
                let text = self.walk_source().node_text(node);
                let name = text.rsplit('.').next().unwrap_or(text);
                if !is_builtin_type(name) {
                    self.emit_type_ref(name, node, owner);
                }
                return;
            }
            "tuple_element" => {
                if let Some(ty) = node.child_by_field_name("type") {
                    self.walk_csharp_type_position(ty, owner);
                }
                return;
            }
            _ => {}
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.walk_csharp_type_position(child, owner);
        }
    }
}
