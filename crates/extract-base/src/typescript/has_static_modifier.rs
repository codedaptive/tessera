//! hasStaticModifier, fork 4fdda779 languages/typescript.ts:6-16; javascript.ts:83 reuses it.

use ::tree_sitter::Node;

/// A class member's own `static` keyword, never a member named `static()`.
pub(crate) fn has_static_modifier(node: Node) -> bool {
    node.children(&mut node.walk()).any(|child| child.kind() == "static")
}
