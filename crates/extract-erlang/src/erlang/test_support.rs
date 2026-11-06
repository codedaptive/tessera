//! Test-only Erlang extraction and syntax access, without a second traversal implementation.

use super::ErlangExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::ReferenceKind;

pub fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("src/m.erl", source, &ErlangExtractor::default())
}
pub fn named<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}
pub fn references(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect()
}
pub fn with_root<T>(source: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_erlang::LANGUAGE.into())
        .unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node())
}
