//! Test-only Solidity extraction and syntax access, through the one walker the crate plugs into.

use super::SolidityExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

pub fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("contracts/C.sol", source, &SolidityExtractor)
}
pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.kind == kind && n.name == name)
        .unwrap_or_else(|| panic!("missing {kind:?} {name}: {:?}", result.nodes))
}
pub fn references(result: &ExtractionResult, kind: EdgeKind) -> Vec<&UnresolvedReference> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .collect()
}
/// Calls `f` with the first node of `kind` in pre-order.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&SolidityExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(first(tree.root_node(), kind).unwrap_or_else(|| panic!("no {kind} in {}", tree.root_node().to_sexp())))
}
fn first<'t>(node: ::tree_sitter::Node<'t>, kind: &str) -> Option<::tree_sitter::Node<'t>> {
    if node.kind() == kind {
        return Some(node);
    }
    let mut cursor = node.walk();
    let children: Vec<_> = node.children(&mut cursor).collect();
    children.into_iter().find_map(|child| first(child, kind))
}
