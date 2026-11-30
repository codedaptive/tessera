//! Test-only ArkTS extraction and lookups, through the one walker the crate plugs into: its pure walk, with a fixed
//! `updated_at` and the value-refs switch on, so no test reads the clock or the environment. The tests' expected
//! values are written from fork 4fdda779's code (arkts.ts and extractCall's ArkTS branch); the fork's own output is
//! compared in crates/extract/tests/extract (arkts_calls, arkts_golden).

use super::ArktsExtractor;
use ::extract_base::tree_sitter::{extract_tree_sitter_with, LanguageExtractor};
use ::extract_base::ExtractCancel;
use ::shared::{EdgeKind, ExtractionResult, ReferenceKind};

pub fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter_with(
        "entry/src/main/ets/pages/Index.ets",
        source,
        &ArktsExtractor::default(),
        &ExtractCancel::new(),
        1_700_000_000_123,
        true,
        None,
    )
    .expect("an uncancelled walk returns a result")
}

/// Every reference of `kind` as (name, line, column, the name of the node it is from).
pub fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<(String, u32, u32, String)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| {
            let from = result.nodes.iter().find(|n| n.id == r.from_node_id).map_or(String::new(), |n| n.name.clone());
            (r.reference_name.clone(), r.line, r.column, from)
        })
        .collect()
}

/// The calls `source` makes, as `refs` gives them.
pub fn calls(source: &str) -> Vec<(String, u32, u32, String)> {
    refs(&run(source), EdgeKind::Calls)
}

pub fn call(name: &str, line: u32, column: u32, from: &str) -> (String, u32, u32, String) {
    (name.to_string(), line, column, from.to_string())
}

/// The decorators of the node named `name`.
pub fn decorators(result: &ExtractionResult, name: &str) -> Option<Vec<String>> {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
        .decorators
        .clone()
}

/// Calls `f` with the first node of `kind` in `source`, in pre-order.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&ArktsExtractor::default().grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    f(first(tree.root_node(), kind).unwrap_or_else(|| panic!("no {kind} in {}", tree.root_node().to_sexp())))
}

fn first<'t>(node: ::tree_sitter::Node<'t>, kind: &str) -> Option<::tree_sitter::Node<'t>> {
    if node.kind() == kind {
        return Some(node);
    }
    let children: Vec<_> = node.children(&mut node.walk()).collect();
    children.into_iter().find_map(|child| first(child, kind))
}
