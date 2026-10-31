use super::fake_tool::{echo, FailingTool};
use super::ToolRegistry;
use serde_json::json;

#[test]
fn tools_are_listed_in_registration_order() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_b"));
    registry.register(echo("codegraph_a"));
    let names: Vec<_> = registry
        .definitions()
        .iter()
        .map(|d| d["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("codegraph_b"), json!("codegraph_a")]);
}

#[test]
fn a_second_tool_with_a_registered_name_replaces_the_first_in_place() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_fail"));
    registry.register(echo("codegraph_x"));
    registry.register(Box::new(FailingTool));
    let defs = registry.definitions();
    assert_eq!(defs.len(), 2);
    assert_eq!(defs[0]["description"], json!("Fails."));
    assert_eq!(defs[1]["name"], json!("codegraph_x"));
}
