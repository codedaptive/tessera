//! dartInnerSignature, fork 4fdda779 languages/dart.ts:308-320.

use ::tree_sitter::Node;

/// The function, getter or setter signature a `method_signature` wraps (Dart nests a method's signature one
/// level); any other node, or a wrapper holding none of them, is its own signature.
pub(super) fn dart_inner_signature(node: Node) -> Node {
    if node.kind() != "method_signature" {
        return node;
    }
    node.named_children(&mut node.walk())
        .find(|c| matches!(c.kind(), "function_signature" | "getter_signature" | "setter_signature"))
        .unwrap_or(node)
}
