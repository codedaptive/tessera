//! A C declaration is a constant when a direct `type_qualifier` child reads `const`; a qualifier inside a pointer
//! declarator (`char *const p`) is not checked (c-cpp.ts `isConstDeclaration` at 4fdda779).

use ::tree_sitter::Node;

pub(super) fn is_const_declaration(node: Node, source: &str) -> bool {
    node.named_children(&mut node.walk())
        .any(|child| child.kind() == "type_qualifier" && &source[child.byte_range()] == "const")
}
