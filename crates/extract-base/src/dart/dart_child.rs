//! The `node.namedChildren.find((c) => c.type === kind)` lookup languages/dart.ts uses throughout (fork 4fdda779).

use ::tree_sitter::Node;

/// The first named child of `node` whose kind is `kind`.
pub(super) fn dart_child<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    node.named_children(&mut node.walk()).find(|c| c.kind() == kind)
}
