//! Test-only: parse Kotlin as written (no pre-parse) and pick nodes out of the tree.

use ::tree_sitter::{Node, Tree};

pub(super) fn parse_kotlin(source: &str) -> Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("kotlin").unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

/// Every node of `kind` under `root`, in source order (pre-order).
pub(super) fn nodes_of_kind<'t>(root: Node<'t>, kind: &str) -> Vec<Node<'t>> {
    all_nodes(root).into_iter().filter(|node| node.kind() == kind).collect()
}

/// Every node under `root`, `root` included, in pre-order.
pub(super) fn all_nodes(root: Node) -> Vec<Node> {
    let mut out = vec![root];
    let mut index = 0;
    while index < out.len() {
        let node = out[index];
        let children: Vec<Node> = node.children(&mut node.walk()).collect();
        out.splice(index + 1..index + 1, children);
        index += 1;
    }
    out
}
