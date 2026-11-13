//! CLI edges match the fork's property order and always include provenance.

use super::cli_edge;
use ::shared::{Edge, Provenance};
use serde_json::{json, Value};

fn bare_edge() -> Edge {
    serde_json::from_value(json!({"source": "a", "target": "b", "kind": "calls"})).unwrap()
}

fn keys(value: &Value) -> Vec<&str> {
    value.as_object().unwrap().keys().map(String::as_str).collect()
}

#[test]
fn bare_edge_has_null_provenance_last() {
    let out = cli_edge(&bare_edge());
    assert_eq!(keys(&out), ["source", "target", "kind", "provenance"]);
    assert_eq!(out.to_string(), r#"{"source":"a","target":"b","kind":"calls","provenance":null}"#);
}

#[test]
fn metadata_and_location_precede_null_provenance() {
    let edge: Edge = serde_json::from_value(json!({
        "source": "a", "target": "b", "kind": "calls",
        "metadata": {"confidence": 0.7, "resolvedBy": "exact-match", "refName": "insertEntry"},
        "line": 445, "column": 18
    })).unwrap();
    let out = cli_edge(&edge);
    assert_eq!(keys(&out), ["source", "target", "kind", "metadata", "line", "column", "provenance"]);
    assert_eq!(out.to_string(), r#"{"source":"a","target":"b","kind":"calls","metadata":{"confidence":0.7,"resolvedBy":"exact-match","refName":"insertEntry"},"line":445,"column":18,"provenance":null}"#);
}

#[test]
fn heuristic_provenance_is_a_string() {
    let edge = Edge { provenance: Some(Provenance::Heuristic), ..bare_edge() };
    assert_eq!(cli_edge(&edge).to_string(), r#"{"source":"a","target":"b","kind":"calls","provenance":"heuristic"}"#);
}
