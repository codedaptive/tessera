//! The fork's `node.namedChildren.find((c) => c.type === kind)`, which the Pascal walk asks everywhere.

use ::tree_sitter::Node;

/// The first named child of `node` whose kind is `kind`.
pub(crate) fn pascal_named_child<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    let found = node.named_children(&mut cursor).find(|c| c.kind() == kind);
    found
}
