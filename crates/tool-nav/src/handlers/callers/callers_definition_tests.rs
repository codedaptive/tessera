use super::callers_definition::callers_definition;

#[test]
fn is_the_forks_definition() {
    let definition = callers_definition();
    assert_eq!(definition["name"], "callers");
    let properties = definition["inputSchema"]["properties"].as_object().unwrap();
    let names: Vec<&str> = properties.keys().map(String::as_str).collect();
    assert_eq!(names, ["symbol", "file", "limit", "format", "projectPath"]);
    assert_eq!(properties["limit"]["default"], 20);
    assert_eq!(properties["format"]["type"], "string");
    assert_eq!(properties["format"]["enum"], serde_json::json!(["text", "json"]));
    assert_eq!(
        definition["inputSchema"]["required"],
        serde_json::json!(["symbol"])
    );
    assert_eq!(definition["annotations"]["readOnlyHint"], true);
    let description = definition["description"].as_str().unwrap();
    for token in ["[ccting] saved ≈ N tokens (estimate)", "savings_line", "CCTING_TOKENS_SAVED", "savings.jsonl"] {
        assert!(description.contains(token), "description lacks {token}");
    }
}
