//! isAsync, fork 4fdda779 languages/typescript.ts:278-284 and javascript.ts:74-80.

use ::tree_sitter::Node;

/// Whether the node has an `async` keyword child.
pub(crate) fn has_async_child(node: Node) -> bool {
    node.children(&mut node.walk()).any(|child| child.kind() == "async")
}
