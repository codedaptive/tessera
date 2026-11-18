//! The `fun interface` misparse (kotlin.ts:153-177 at 4fdda779, isFunInterfaceNode): an anonymous `fun` token and
//! a `user_type` named `interface`, directly or inside an `ERROR` child (pattern 2b).

use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

pub(super) fn is_fun_interface_node(node: Node, source: &WalkSource<'_>) -> bool {
    let mut has_fun = false;
    let mut has_interface_type = false;
    for child in node.children(&mut node.walk()) {
        has_fun |= child.kind() == "fun" && !child.is_named();
        has_interface_type |= names_interface(child, source)
            || (child.kind() == "ERROR" && child.children(&mut child.walk()).any(|gc| names_interface(gc, source)));
    }
    has_fun && has_interface_type
}

fn names_interface(node: Node, source: &WalkSource<'_>) -> bool {
    node.kind() == "user_type"
        && node
            .named_children(&mut node.walk())
            .find(|child| child.kind() == "type_identifier")
            .is_some_and(|id| source.node_text(id) == "interface")
}
