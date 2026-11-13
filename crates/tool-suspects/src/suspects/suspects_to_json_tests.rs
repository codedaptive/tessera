use super::*;

fn sample(confidence: f64) -> Suspect {
    Suspect {
        target_id: "t".into(), target_name: "f".into(), target_qualified_name: "T::f".into(),
        target_kind: "method".into(), target_file: "t.rs".into(), target_line: 3,
        language: "rust".into(), flags: vec![SuspectFlag::LowConfidence], definitions: 2,
        score: 1, edge_count: 1,
        edges: vec![SuspectEdge { caller_id: "c".into(), caller_name: "call".into(), caller_file: "c.rs".into(),
            line: None, ref_name: None, resolved_by: "fuzzy".into(), confidence, flags: vec![SuspectFlag::LowConfidence] }],
    }
}

#[test]
fn json_key_order_nulls_and_integral_confidence_match_fork() {
    assert_eq!(suspects_to_json(&[sample(1.0)]).to_string(), concat!(
        "{\"version\":1,\"suspects\":[{\"targetId\":\"t\",\"targetName\":\"f\",",
        "\"targetQualifiedName\":\"T::f\",\"targetKind\":\"method\",\"targetFile\":\"t.rs\",",
        "\"targetLine\":3,\"language\":\"rust\",\"flags\":[\"low-confidence\"],\"definitions\":2,",
        "\"score\":1,\"edgeCount\":1,\"edges\":[{\"callerId\":\"c\",\"callerName\":\"call\",",
        "\"callerFile\":\"c.rs\",\"line\":null,\"refName\":null,\"resolvedBy\":\"fuzzy\",",
        "\"confidence\":1,\"flags\":[\"low-confidence\"]}]}]}"
    ));
}

#[test]
fn json_nonfinite_confidence_is_null_and_negative_zero_is_zero() {
    assert_eq!(suspects_to_json(&[sample(f64::NAN)])["suspects"][0]["edges"][0]["confidence"], serde_json::Value::Null);
    assert_eq!(suspects_to_json(&[sample(f64::INFINITY)])["suspects"][0]["edges"][0]["confidence"], serde_json::Value::Null);
    assert_eq!(suspects_to_json(&[sample(-0.0)])["suspects"][0]["edges"][0]["confidence"].to_string(), "0");
}

#[test]
fn json_text_uses_two_space_indentation_and_fork_order() {
    assert_eq!(suspects_json_text(&[sample(1.0)]), r#"{
  "version": 1,
  "suspects": [
    {
      "targetId": "t",
      "targetName": "f",
      "targetQualifiedName": "T::f",
      "targetKind": "method",
      "targetFile": "t.rs",
      "targetLine": 3,
      "language": "rust",
      "flags": [
        "low-confidence"
      ],
      "definitions": 2,
      "score": 1,
      "edgeCount": 1,
      "edges": [
        {
          "callerId": "c",
          "callerName": "call",
          "callerFile": "c.rs",
          "line": null,
          "refName": null,
          "resolvedBy": "fuzzy",
          "confidence": 1,
          "flags": [
            "low-confidence"
          ]
        }
      ]
    }
  ]
}"#);
}
