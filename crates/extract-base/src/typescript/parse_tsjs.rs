//! Test support: parse a snippet with the TypeScript, TSX or JavaScript grammar and find nodes in it.

use ::tree_sitter::{Node, Tree};

/// `grammar` is a ::kernel::langs::grammar_for name: "typescript", "tsx" or "javascript".
pub(crate) fn parse(grammar: &str, source: &str) -> Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for(grammar).unwrap()).unwrap();
    parser.parse(source, None).unwrap()
}

/// The first node of `kind` in a depth-first, pre-order walk from `node`.
pub(crate) fn first_of_kind<'a>(node: Node<'a>, kind: &str) -> Node<'a> {
    find(node, kind).unwrap_or_else(|| panic!("no {kind} node"))
}

fn find<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    if node.kind() == kind {
        return Some(node);
    }
    node.children(&mut node.walk()).find_map(|child| find(child, kind))
}
