//! The `argument_part` test languages/dart.ts:301, 492-493 and 792 make (fork 4fdda779).

use ::tree_sitter::Node;

/// Whether `node` is a selector holding an `argument_part`: the `(…)` of a call.
pub(super) fn is_dart_call_selector(node: Node) -> bool {
    node.kind() == "selector" && node.named_children(&mut node.walk()).any(|c| c.kind() == "argument_part")
}
