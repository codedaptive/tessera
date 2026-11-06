use super::search_definition::search_definition;

#[test]
fn is_the_forks_definition_with_the_session_scope_override() {
    let definition = search_definition();
    assert_eq!(definition["name"], "codegraph_search");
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
}
