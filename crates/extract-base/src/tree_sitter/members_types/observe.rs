//! Test-only readers over an extraction result shared by the crate's tree_sitter tests: names, kinds, signatures and references.
//! A fixture that does not parse as its grammar fails at the parse check, so a behaviour failure never hides one.

use super::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

pub fn extract_checked(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    let language = crate::tree_sitter::LanguageExtractor::grammar(native);
    parser.set_language(&language).expect("language");
    let tree = parser.parse(source, None).expect("tree");
    assert!(
        !tree.root_node().has_error(),
        "fixture does not parse as {}: {source}",
        native.grammar_id
    );
    extract_tree_sitter(path, source, native)
}

pub fn nodes_named<'a>(result: &'a ExtractionResult, name: &str) -> Vec<(NodeKind, Option<&'a str>)> {
    result
        .nodes
        .iter()
        .filter(|n| n.name == name)
        .map(|n| (n.kind, n.signature.as_deref()))
        .collect()
}

pub fn kinds_named(result: &ExtractionResult, name: &str) -> Vec<NodeKind> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| n.kind).collect()
}

pub fn node_named<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a Node> {
    result.nodes.iter().find(|n| n.name == name)
}

pub fn all_refs<'a>(result: &'a ExtractionResult, kind: EdgeKind) -> Vec<&'a str> {
    let mut names: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect();
    names.sort();
    names
}

pub fn refs_from<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    let mut names: Vec<&str> = result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect();
    names.sort();
    names
}
