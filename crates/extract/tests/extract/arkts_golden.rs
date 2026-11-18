//! Fixtures from banggx/account_app_harmonyos, Apache-2.0 (license alongside the fixtures).
//! Goldens are fork 4fdda779's extractFromSource output (walker path, language arkts, each fixture's relative path
//! as file path; updatedAt dropped), not Tessera's, made with a harness kept outside the tree.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;
use ::shared::{ExtractionResult, Language};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/extract")
}

fn paths() -> Vec<String> {
    let mut paths: Vec<String> = std::fs::read_dir(root().join("golden/arkts"))
        .unwrap()
        .map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".json").unwrap().replace("__", "/")
        })
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 32);
    paths
}

fn extract(path: &str) -> ExtractionResult {
    let source = std::fs::read_to_string(root().join("fixtures/arkts/account_app").join(path)).unwrap();
    let result = ::extract::extract_markup_file(path, &source, Language::Arkts);
    assert!(result.is_ok(), "{path}: {result:?}");
    result.unwrap()
}

fn calls(values: &[Value]) -> Vec<String> {
    let mut calls: Vec<String> = values.iter().filter(|v| v["referenceKind"] == "calls").map(Value::to_string).collect();
    calls.sort();
    calls
}

#[test]
fn arkts_account_app_matches_fork_goldens() {
    for path in paths() {
        let result = extract(&path);
        let golden: Value = serde_json::from_str(&std::fs::read_to_string(
            root().join("golden/arkts").join(format!("{}.json", path.replace('/', "__"))),
        ).unwrap()).unwrap();
        let nodes: Vec<Value> = result.nodes.iter().map(|node| {
            let mut value = serde_json::to_value(node).unwrap();
            value.as_object_mut().unwrap().remove("updatedAt");
            value
        }).collect();
        assert_eq!(Value::from(nodes), golden["nodes"], "{path}: nodes");
        assert_eq!(serde_json::to_value(&result.edges).unwrap(), golden["edges"], "{path}: edges");
        let refs = serde_json::to_value(&result.unresolved_references).unwrap();
        assert_eq!(calls(refs.as_array().unwrap()), calls(golden["unresolvedReferences"].as_array().unwrap()), "{path}: calls");
        assert_eq!(serde_json::to_value(&result.errors).unwrap(), golden["errors"], "{path}: errors");
    }
}

#[test]
fn arkts_account_app_node_kind_totals() {
    let mut counts = BTreeMap::new();
    for path in paths() {
        for node in extract(&path).nodes {
            *counts.entry(node.kind.as_str().to_owned()).or_insert(0usize) += 1;
        }
    }
    assert_eq!(counts.values().sum::<usize>(), 431);
    let expected = [
        ("file", 32), ("property", 114), ("method", 106), ("import", 88),
        ("enum_member", 31), ("struct", 15), ("class", 14), ("constant", 13),
        ("interface", 8), ("enum", 6), ("function", 4),
    ].into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    assert_eq!(counts, expected);
}
