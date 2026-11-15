//! Test support: parse a Dart snippet and find nodes in it.

use ::tree_sitter::{Node, Tree};

pub(super) fn parse(source: &str) -> Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("dart").unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

/// The first node of `kind` in a depth-first, pre-order walk from `node`.
pub(super) fn first_of_kind<'a>(node: Node<'a>, kind: &str) -> Node<'a> {
    find(node, kind).unwrap_or_else(|| panic!("no {kind} node in {}", node.to_sexp()))
}

/// Every node of `kind` under `node`, in pre-order.
pub(super) fn all_of_kind<'a>(node: Node<'a>, kind: &str) -> Vec<Node<'a>> {
    let mut found = Vec::new();
    collect(node, kind, &mut found);
    found
}

fn collect<'a>(node: Node<'a>, kind: &str, found: &mut Vec<Node<'a>>) {
    if node.kind() == kind {
        found.push(node);
    }
    for child in node.children(&mut node.walk()) {
        collect(child, kind, found);
    }
}

fn find<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    if node.kind() == kind {
        return Some(node);
    }
    node.children(&mut node.walk()).find_map(|child| find(child, kind))
}
