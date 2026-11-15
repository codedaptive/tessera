//! An `ERROR` node that is a class body, starting with `{` (kotlin.ts:367-373, 449-455 at 4fdda779): a nested
//! `fun interface` makes the parent's body misparse this way, holding the parent's methods.

use ::tree_sitter::Node;

pub(super) fn is_error_class_body(node: Node) -> bool {
    node.kind() == "ERROR" && node.child(0).is_some_and(|first| first.kind() == "{")
}
