//! Test-only Luau parsing support.

use ::tree_sitter::{Node, Tree};

pub(super) fn parse(source: &str) -> Tree {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&::kernel::langs::grammar_for("luau").unwrap()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
    tree
}

pub(super) fn first_of_kind<'a>(node: Node<'a>, kind: &str) -> Node<'a> {
    fn find<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
        if node.kind() == kind {
            return Some(node);
        }
        node.named_children(&mut node.walk()).find_map(|child| find(child, kind))
    }
    find(node, kind).unwrap_or_else(|| panic!("no {kind} node in {}", node.to_sexp()))
}
