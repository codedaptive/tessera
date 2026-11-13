//! A hook-free Pascal configuration and assertions for walker tests.

use super::super::{extract_tree_sitter, LanguageExtractor, WalkerOptions};
use ::shared::{EdgeKind, ExtractionResult, Language, Node, NodeKind, ReferenceKind};

struct PascalTestExtractor;

impl LanguageExtractor for PascalTestExtractor {
    fn grammar(&self) -> tree_sitter::Language { tree_sitter_pascal::LANGUAGE.into() }
    fn language(&self) -> Language { Language::Pascal }
    fn function_types(&self) -> &'static [&'static str] { &["declProc"] }
    fn class_types(&self) -> &'static [&'static str] { &["declClass"] }
    fn method_types(&self) -> &'static [&'static str] { &["declProc"] }
    fn interface_types(&self) -> &'static [&'static str] { &["declIntf"] }
    fn enum_types(&self) -> &'static [&'static str] { &["declEnum"] }
    fn type_alias_types(&self) -> &'static [&'static str] { &["declType"] }
    fn import_types(&self) -> &'static [&'static str] { &["declUses"] }
    fn call_types(&self) -> &'static [&'static str] { &["exprCall"] }
    fn variable_types(&self) -> &'static [&'static str] { &["declField", "declConst"] }
    fn params_field(&self) -> &'static str { "args" }
    fn return_field(&self) -> &'static str { "type" }
    fn options(&self) -> WalkerOptions {
        WalkerOptions { signature_as_written: true, ..WalkerOptions::default() }
    }
}

pub(super) fn extract(source: &str) -> ExtractionResult {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_pascal::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(!tree.root_node().has_error(), "fixture must parse cleanly: {}", tree.root_node().to_sexp());
    extract_tree_sitter("Test.pas", source, &PascalTestExtractor)
}

pub(super) fn node<'a>(result: &'a ExtractionResult, kind: NodeKind, qn: &str, start: u32, end: u32) -> &'a Node {
    let matching: Vec<_> = result.nodes.iter().filter(|n| n.kind == kind && n.qualified_name == qn).collect();
    assert_eq!(matching.len(), 1, "expected one {kind:?} {qn}: {:?}", result.nodes);
    let found = matching[0];
    assert_eq!((found.start_line, found.end_line), (start, end));
    found
}

pub(super) fn contains(result: &ExtractionResult, parent: &Node, child: &Node) {
    assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Contains && e.source == parent.id && e.target == child.id));
}

pub(super) fn reference(result: &ExtractionResult, parent: &Node, name: &str, kind: EdgeKind, line: u32) {
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == parent.id && r.reference_name == name && r.reference_kind == ReferenceKind::Edge(kind) && r.line == line), "missing {kind:?} {name} at {line}: {:?}", result.unresolved_references);
}
