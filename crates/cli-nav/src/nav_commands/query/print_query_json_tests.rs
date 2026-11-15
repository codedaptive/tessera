use super::print_query_json;
use ::search::search::rank::SearchResult;
use serde_json::{json, Value};

fn hit(id: &str, score: f64) -> SearchResult {
    let node = serde_json::from_value(json!({
        "id": id, "kind": "function", "name": id, "qualifiedName": id, "filePath": "a.ts",
        "language": "typescript", "startLine": 3, "endLine": 4, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap();
    SearchResult { node, score }
}

fn print(results: &[SearchResult], truncated: bool, limit: f64) -> (String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    print_query_json(results, truncated, limit, &mut out, &mut err).unwrap();
    (String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn rit_the_answer_is_a_pretty_printed_array_of_the_results_in_order() {
    let (out, err) = print(&[hit("one", 12.5), hit("two", 3.25)], false, 10.0);
    assert!(out.starts_with("[\n  {\n"), "{out}");
    assert!(out.ends_with("}\n]\n"), "{out}");
    let parsed: Value = serde_json::from_str(&out).unwrap();
    let list = parsed.as_array().unwrap();
    assert_eq!(list.len(), 2);
    for (entry, (id, score)) in list.iter().zip([("one", 12.5), ("two", 3.25)]) {
        assert_eq!(entry["node"]["id"], id);
        assert_eq!(entry["score"], score);
    }
    assert_eq!(err, "");
}

#[test]
fn rit_no_results_is_an_empty_array() {
    assert_eq!(print(&[], false, 10.0), ("[]\n".to_string(), String::new()));
}

#[test]
fn rit_a_cut_is_reported_on_stderr_with_the_limit_as_javascript_prints_it() {
    let (out, err) = print(&[hit("one", 1.0)], true, 1.0);
    assert_eq!(serde_json::from_str::<Value>(&out).unwrap().as_array().unwrap().len(), 1);
    assert_eq!(err, "Results truncated at 1; pass --limit to widen.\n");
    for (limit, text) in [(0.0, "0"), (-0.0, "0"), (-1.0, "-1"), (-1e21, "-1e+21")] {
        assert_eq!(print(&[], true, limit).1, format!("Results truncated at {text}; pass --limit to widen.\n"), "{limit}");
    }
}
