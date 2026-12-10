use super::search_definition::search_definition;

#[test]
fn is_the_forks_definition_with_the_session_scope_override() {
    let definition = search_definition();
    assert_eq!(definition["name"], "search");
    let properties = definition["inputSchema"]["properties"].as_object().unwrap();
    let names: Vec<&str> = properties.keys().map(String::as_str).collect();
    assert_eq!(names, ["query", "kind", "limit", "scope", "projectPath"]);
    assert_eq!(
        properties["scope"]["enum"],
        serde_json::json!(["focus", "repo"])
    );
    assert_eq!(
        definition["inputSchema"]["required"],
        serde_json::json!(["query"])
    );
    assert_eq!(properties["kind"]["enum"][4], "type");
    assert_eq!(definition["annotations"]["readOnlyHint"], true);
    let description = definition["description"].as_str().unwrap();
    for token in ["[ccting] saved ≈ N tokens (estimate)", "savings_line", "CCTING_TOKENS_SAVED", "savings.jsonl"] {
        assert!(description.contains(token), "description lacks {token}");
    }
}
