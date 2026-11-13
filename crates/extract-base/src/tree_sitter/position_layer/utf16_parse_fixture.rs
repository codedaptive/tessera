//! Test fixture: a short Rust source with multi-byte characters and CRLF lines, parsed as UTF-16.

use crate::tree_sitter::{parse_source, ParseEncoding, PositionLayer};
use ::tree_sitter::{Node, Parser, Tree};

/// UTF-8 bytes: `"` at 16, `é` 17..19, `😀` 19..23, `"` at 23, `;` at 24, CRLF 25..27, `fn b() {}` 27..36.
/// UTF-16 code units: `;` at 21, `fn b() {}` 24..33; the raw tree counts two bytes per code unit.
pub(super) const SOURCE: &str = "const S: &str = \"é😀\";\r\nfn b() {}\r\n";

pub(super) fn parse_utf16() -> (Tree, PositionLayer) {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let (tree, layer) = parse_source(&mut parser, SOURCE, ParseEncoding::Utf16).unwrap();
    assert!(!tree.root_node().has_error());
    (tree, layer)
}

/// The first node of `kind` in preorder from `node`.
pub(super) fn first_of_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    if node.kind() == kind {
        return Some(node);
    }
    let mut cursor = node.walk();
    let children: Vec<Node<'a>> = node.children(&mut cursor).collect();
    children.into_iter().find_map(|child| first_of_kind(child, kind))
}
