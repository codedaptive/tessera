//! Test-only cfml syntax access through the real tag grammar, and the tag walk's results.

use super::{cfml_grammar, CfmlExtractor};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

/// `source` walked tag by tag from a fresh file node (`walk_program`), with no delegated block or tag expression
/// extracted.
pub fn walked<'a>(path: &'a str, source: &'a str) -> CfmlExtractor<'a> {
    let mut extractor = CfmlExtractor::new(path, source, Language::Cfml, 0);
    with_root(source, |root| {
        let file_id = extractor.create_file_node();
        extractor.walk_program(root, &file_id);
    });
    extractor
}

/// `(kind, qualified name, start line, end line)` of every node, in order.
pub fn nodes<'e>(extractor: &'e CfmlExtractor) -> Vec<(NodeKind, &'e str, u32, u32)> {
    extractor.result.nodes.iter().map(|n| (n.kind, n.qualified_name.as_str(), n.start_line, n.end_line)).collect()
}

/// `(name, owner's qualified name, line)` of every reference of `kind`, in order.
pub fn refs<'e>(extractor: &'e CfmlExtractor, kind: EdgeKind) -> Vec<(&'e str, &'e str, u32)> {
    let owner = |id: &str| extractor.result.nodes.iter().find(|n| n.id == id).map_or("?", |n| n.qualified_name.as_str());
    extractor
        .result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), owner(&r.from_node_id), r.line))
        .collect()
}

/// `(source's qualified name, target's qualified name)` of every `contains` edge, in order.
pub fn contains<'e>(extractor: &'e CfmlExtractor) -> Vec<(&'e str, &'e str)> {
    let name = |id: &str| extractor.result.nodes.iter().find(|n| n.id == id).map_or("?", |n| n.qualified_name.as_str());
    extractor.result.edges.iter().map(|e| (name(&e.source), name(&e.target))).collect()
}

/// Parses `source` with the cfml grammar and hands `f` the first node of `kind` in pre-order.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&cfml_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}

/// Parses `source` with the cfml grammar and hands `f` its root.
pub fn with_root<T>(source: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&cfml_grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(tree.root_node())
}
