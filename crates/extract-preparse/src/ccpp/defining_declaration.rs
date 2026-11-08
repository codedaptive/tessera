//! The `declaration` a class, struct, union or enum is defined in the type of (`struct Foo { … } foo;`), or none for
//! one written on its own, in a typedef or in a member's type (c-cpp.ts `definingDeclaration` at 4fdda779).

use ::extract_base::tree_sitter::C_CLASS_LIKE_SPECIFIERS;
use ::tree_sitter::Node;

pub(super) fn defining_declaration(node: Node) -> Option<Node> {
    if !C_CLASS_LIKE_SPECIFIERS.contains(&node.kind()) || node.child_by_field_name("body").is_none() {
        return None;
    }
    node.parent().filter(|parent| {
        parent.kind() == "declaration" && parent.child_by_field_name("type").map(|ty| ty.id()) == Some(node.id())
    })
}
