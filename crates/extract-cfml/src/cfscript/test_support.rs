//! Test-only cfscript syntax access and extraction through the real grammar and the shared walker.

use super::CfscriptExtractor;
use ::extract_base::tree_sitter::{extract_tree_sitter, LanguageExtractor};
use ::shared::{EdgeKind, ExtractionResult, ReferenceKind};

/// Parses `source` as cfscript and hands `f` the first node of `kind` in pre-order, with the source.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node, &str) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&CfscriptExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node, source);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}

pub fn run(path: &str, source: &str) -> ExtractionResult {
    extract_tree_sitter(path, source, &CfscriptExtractor)
}

/// `(name, line)` of every reference of `kind`, in order.
pub fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<(&str, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), r.line))
        .collect()
}
