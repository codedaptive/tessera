//! A C declaration is a constant when a direct `type_qualifier` child reads `const`; a qualifier inside a pointer
//! declarator (`char *const p`) is not checked (c-cpp.ts `isConstDeclaration` at 4fdda779).

use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub fn is_const_declaration(node: Node, source: &WalkSource<'_>) -> bool {
    node.named_children(&mut node.walk())
        .any(|child| child.kind() == "type_qualifier" && source.node_text(child) == "const")
}
