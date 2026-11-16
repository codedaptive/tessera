//! A syntax node's named children, collected so a walk can index them and look ahead.

use ::tree_sitter::Node;

pub(crate) fn named_children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}
