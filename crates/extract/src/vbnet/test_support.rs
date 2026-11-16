//! Test-only VB.NET syntax: a parse with the extractor's grammar and pre-order node lookups.

use super::VbnetExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::tree_sitter::Node;

/// Parses `source` with the VB.NET grammar and hands `f` the root.
pub fn with_tree(source: &str, f: impl FnOnce(Node)) {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&VbnetExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node());
}

/// Every node of `kind` under `node` (itself included), in pre-order.
pub fn all_of_kind<'t>(node: Node<'t>, kind: &str) -> Vec<Node<'t>> {
    let mut found = Vec::new();
    collect(node, kind, &mut found);
    found
}

fn collect<'t>(node: Node<'t>, kind: &str, found: &mut Vec<Node<'t>>) {
    if node.kind() == kind {
        found.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect(child, kind, found);
    }
}

/// The first node of `kind` under `node`, in pre-order.
pub fn first_of_kind<'t>(node: Node<'t>, kind: &str) -> Node<'t> {
    all_of_kind(node, kind).into_iter().next().unwrap_or_else(|| panic!("no {kind} in {}", node.to_sexp()))
}

/// The whole extraction of `source` as a VB.NET file.
pub fn extract(source: &str) -> ExtractionResult {
    crate::extract_markup_file("Fixture.vb", source, Language::Vbnet).unwrap()
}
