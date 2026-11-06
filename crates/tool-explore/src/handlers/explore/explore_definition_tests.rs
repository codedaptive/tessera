use super::*;
#[test]
fn schema_matches_pinned_explore_and_it_is_registered() {
    let d = explore_definition();
    assert_eq!(d["name"], "codegraph_explore");
    assert_eq!(d["inputSchema"]["required"], serde_json::json!(["query"]));
    let p = d["inputSchema"]["properties"].as_object().unwrap();
    assert_eq!(
        p.keys().map(String::as_str).collect::<Vec<_>>(),
        ["query", "maxFiles", "scope", "projectPath"]
    );
    assert_eq!(p["maxFiles"]["type"], "number");
    assert_eq!(p["scope"]["enum"], serde_json::json!(["focus", "repo"]));
    assert!(!p.contains_key("_cgExploreSession"));
    assert!(!p.contains_key("fresh"));
    assert_eq!(d["_meta"]["anthropic/alwaysLoad"], true);
    assert_eq!(
        d["annotations"],
        crate::tools::handlers::read_only_annotations()
    );
    assert!(d["description"]
        .as_str()
        .unwrap()
        .starts_with("PRIMARY TOOL — call FIRST"));
    assert!(crate::tools::registry::tool_registry()
        .get("codegraph_explore")
        .is_some());
}
