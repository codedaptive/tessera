//! A constructor prototype in a class body (`Widget(int size);`), which carries its parameters as the signature even
//! when its body is in another file (c-cpp.ts `isCppConstructorDeclaration` at 4fdda779).

use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

pub(super) fn is_cpp_constructor_declaration(node: Node, source: &WalkSource<'_>) -> bool {
    if node.kind() != "declaration" || node.child_by_field_name("type").is_some() {
        return false;
    }
    let Some(owner) = node.parent().and_then(|parent| parent.parent()) else {
        return false;
    };
    if !matches!(owner.kind(), "class_specifier" | "struct_specifier" | "union_specifier") {
        return false;
    }
    let text = |n: Node| source.node_text(n);
    let Some(declarator) = node.child_by_field_name("declarator").filter(|d| d.kind() == "function_declarator") else {
        return false;
    };
    // Both sides absent compare equal, as the fork's `undefined === undefined` does.
    declarator.child_by_field_name("declarator").map(text) == owner.child_by_field_name("name").map(text)
}
