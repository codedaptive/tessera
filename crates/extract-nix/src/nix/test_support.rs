//! Test-only Nix extraction and syntax access, without a second traversal implementation.

use super::NixExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind, UnresolvedReference};

pub fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("default.nix", source, &NixExtractor)
}
pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.kind == kind && n.name == name)
        .unwrap_or_else(|| panic!("missing {kind:?} {name}: {:?}", result.nodes))
}
pub fn kinds_and_names(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().skip(1).map(|n| (n.kind, n.name.as_str())).collect()
}
pub fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<&UnresolvedReference> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .collect()
}
pub fn ref_names(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    refs(result, kind).iter().map(|r| r.reference_name.as_str()).collect()
}
/// Parses `source` and hands `f` the first node of `kind` in document order (pre-order).
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    with_node(source, kind, "", f)
}
/// Parses `source` and hands `f` the first node of `kind` whose text starts with `prefix`, in pre-order.
pub fn with_node<T>(source: &str, kind: &str, prefix: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_nix::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == kind && source[node.byte_range()].starts_with(prefix) {
            return f(node);
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            assert!(cursor.goto_parent(), "no {kind} in {source}");
        }
    }
}
