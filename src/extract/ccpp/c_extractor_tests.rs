//! Golden from fork 4fdda779's walker via the defer-fallback fork-extract.js harness.
use super::CExtractor;
use crate::extract::tree_sitter::extract_tree_sitter;
use serde_json::{json, Value};

#[test]
fn u3_ccpp_c_extractor_torture_matches_fork() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback/torture.c")).unwrap();
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback/torture.c.json")).unwrap()).unwrap();
    let result = extract_tree_sitter("torture.c", &source, &CExtractor::default());
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    assert_eq!(json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors}), expected);
}
