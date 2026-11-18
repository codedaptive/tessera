//! PHP qualified types reference their last segment; primitive types and a fixed set of names are skipped.

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn walk_php_type_position(&mut self, node: Node, owner: &str) {
        stack_guard!();
        match node.kind() {
            "primitive_type" => return,
            "name" | "qualified_name" => {
                let name = self.walk_source().node_text(node)
                    .rsplit('\\')
                    .next()
                    .unwrap_or("");
                if !matches!(
                    name,
                    "self"
                        | "static"
                        | "parent"
                        | "mixed"
                        | "object"
                        | "iterable"
                        | "callable"
                        | "void"
                        | "null"
                        | "false"
                        | "true"
                        | "never"
                        | "array"
                        | "int"
                        | "float"
                        | "string"
                        | "bool"
                ) {
                    self.emit_type_ref(name, node, owner);
                }
                return;
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.walk_php_type_position(child, owner);
        }
    }
}
