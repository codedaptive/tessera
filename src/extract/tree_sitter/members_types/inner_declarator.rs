//! A declarator's next part: a field where the grammar gives one, the first named child where it doesn't
//! (c-cpp.ts `innerDeclarator` at 4fdda779).

use ::tree_sitter::Node;

pub(super) fn inner_declarator(declarator: Node) -> Option<Node> {
    declarator.child_by_field_name("declarator").or_else(|| declarator.named_child(0))
}
