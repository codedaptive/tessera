//! Test-only Objective-C extraction and syntax access through the real grammar and the shared walker.

use super::ObjcExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::ExtractionResult;

pub fn run(path: &str, source: &str) -> ExtractionResult {
    extract_tree_sitter(path, source, &ObjcExtractor)
}

/// Each unresolved reference as (kind, name, line).
pub fn refs(result: &ExtractionResult) -> Vec<(::shared::ReferenceKind, &str, u32)> {
    result.unresolved_references.iter().map(|r| (r.reference_kind, r.reference_name.as_str(), r.line)).collect()
}

/// Parses `source` and hands `f` the first named node of `kind` in pre-order.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&ObjcExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}

/// Every named node of `kind` in pre-order, each handed to `f`.
pub fn map_all<T>(source: &str, kind: &str, f: impl Fn(::tree_sitter::Node) -> T) -> Vec<T> {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&ObjcExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut out = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            out.push(f(node));
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.named_children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    out
}
