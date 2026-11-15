//! dartConstructorSignature, fork 4fdda779 languages/dart.ts:332-351.

use super::is_dart_bodiless_ctor::is_dart_bodiless_ctor;
use ::tree_sitter::Node;

fn is_ctor_signature(kind: &str) -> bool {
    matches!(kind, "factory_constructor_signature" | "constructor_signature")
}

/// The constructor signature `node` is, or the one a `method_signature` wraps (`factory Foo.create()`).
pub(super) fn dart_constructor_signature(node: Node) -> Option<Node> {
    if is_ctor_signature(node.kind()) || is_dart_bodiless_ctor(node.kind()) {
        return Some(node);
    }
    if node.kind() != "method_signature" {
        return None;
    }
    node.named_children(&mut node.walk()).find(|c| is_ctor_signature(c.kind()))
}
