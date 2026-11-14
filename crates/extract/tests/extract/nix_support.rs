//! Helpers for assertions on Nix extraction results.

use ::shared::{EdgeKind, ExtractionResult, Language, Node, NodeKind, ReferenceKind};

pub fn extract_nix(path: &str, source: &str) -> ExtractionResult {
    let result = ::extract::extract_markup_file(path, source, Language::Nix);
    assert!(result.is_ok(), "{path}: Nix is refused, not extracted: {result:?}");
    result.unwrap_or_default()
}

pub fn names(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == ReferenceKind::Edge(kind)).map(|r| r.reference_name.as_str()).collect()
}

pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> Option<&'a Node> {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name)
}
