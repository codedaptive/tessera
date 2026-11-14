use super::run_suspects;
use crate::suspects::test_reads::{edge, node, FakeReads};
use resolve_base::context::MemoryContext;
use serde_json::{json, Value};
use store::StoreError;

fn fixture() -> FakeReads {
    FakeReads {
        nodes: vec![
            node("caller1", "first", "function", "swift", "Sources/A/main.swift", 1),
            node("caller2", "second", "function", "swift", "Sources/A/main.swift", 2),
            node("target", "append", "method", "swift", "Sources/B/lib.swift", 10),
            node("other", "append", "method", "swift", "Sources/C/lib.swift", 20),
            node("lower", "work", "function", "swift", "Sources/A/main.swift", 30),
        ],
        edges: vec![
            edge("caller1", "lower", json!({"resolvedBy":"fuzzy", "confidence":0.9}), 9),
            edge("caller1", "target", json!({"resolvedBy":"exact-match", "confidence":0.7}), 11),
            edge("caller2", "target", json!({"resolvedBy":"exact-match", "confidence":0.7}), 12),
        ],
        ..Default::default()
    }
}

fn run(reads: &FakeReads, args: Value) -> Result<String, StoreError> {
    run_suspects(reads, &MemoryContext::default(), args.as_object().unwrap())
}

#[test]
fn unit_b_bad_limit_is_success_guidance() {
    assert_eq!(run(&FakeReads::default(), json!({"limit": 0})).unwrap(),
        "✗ limit must be a positive integer or \"all\".");
}

#[test]
fn unit_b_bad_format_is_success_guidance() {
    assert_eq!(run(&FakeReads::default(), json!({"format": "xml"})).unwrap(),
        "✗ format must be text or json.");
}

#[test]
fn unit_b_empty_graph_text() {
    assert_eq!(run(&FakeReads::default(), json!({})).unwrap(), "No suspect call edges.");
}

#[test]
fn unit_b_empty_graph_json() {
    assert_eq!(run(&FakeReads::default(), json!({"format": "json"})).unwrap(),
        "{\n  \"version\": 1,\n  \"suspects\": []\n}");
}

#[test]
fn unit_b_limit_keeps_only_highest_ranked_target() {
    assert_eq!(run(&fixture(), json!({"limit": 1})).unwrap(),
        "1 suspect targets (2 call edges)\n1. [score 10] Q::append  Sources/B/lib.swift:10  2 call(s)  std-collision, missing-import, several-definitions, low-confidence  defs=2\n    first  Sources/A/main.swift:11  -  exact-match 0.7\n    second  Sources/A/main.swift:12  -  exact-match 0.7");
}

#[test]
fn unit_b_zero_edge_limit_keeps_edge_count() {
    assert_eq!(run(&fixture(), json!({"limit": 1, "maxEdgesPerTarget": 0})).unwrap(),
        "1 suspect targets (2 call edges)\n1. [score 10] Q::append  Sources/B/lib.swift:10  2 call(s)  std-collision, missing-import, several-definitions, low-confidence  defs=2");
}

#[test]
fn unit_b_failing_read_is_an_error() {
    let reads = FakeReads { fail_edges: true, ..Default::default() };
    assert!(matches!(run(&reads, json!({})), Err(StoreError::InvalidPath { path })
        if path == std::path::Path::new("edge-error")));
}
