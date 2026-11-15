//! Whether a property is a `val` (kotlin.ts:123-124, 312-313 at 4fdda779): its `binding_pattern_kind` reads `val`.

use ::tree_sitter::Node;

pub(super) fn kotlin_binding_is_val(node: Node, source: &str) -> bool {
    node.named_children(&mut node.walk())
        .find(|child| child.kind() == "binding_pattern_kind")
        .is_some_and(|binding| &source[binding.byte_range()] == "val")
}
