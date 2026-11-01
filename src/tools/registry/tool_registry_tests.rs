use serde_json::Value;

use super::tool_registry::tool_registry;

#[test]
fn registers_status_then_files_with_project_path_listed_as_required() {
    let registry = tool_registry();
    let definitions = registry.definitions();
    let names: Vec<&Value> = definitions.iter().map(|d| &d["name"]).collect();
    assert_eq!(names, ["codegraph_status", "codegraph_files"]);
    for definition in &definitions {
        assert_eq!(
            definition["inputSchema"]["required"],
            serde_json::json!(["projectPath"])
        );
    }
    assert!(registry.get("codegraph_files").is_some());
    assert!(registry.get("codegraph_node").is_none());
}
