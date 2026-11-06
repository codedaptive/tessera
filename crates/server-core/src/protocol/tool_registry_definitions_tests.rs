use super::fake_tool::{echo, FailingTool};
use super::{Tool, ToolCall, ToolRegistry, ToolResult};
use serde_json::{json, Value};

/// A tool whose schema already requires projectPath, or has projectPath but no required list.
struct SchemaTool(Value);

impl Tool for SchemaTool {
    fn name(&self) -> &str {
        self.0["name"].as_str().unwrap()
    }
    fn definition(&self) -> Value {
        self.0.clone()
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(""))
    }
}

#[test]
fn project_path_is_appended_to_the_tools_own_required_list() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_explore"));
    let defs = registry.definitions();
    assert_eq!(
        defs[0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
    assert_eq!(defs[0]["annotations"], json!({"readOnlyHint": true}));
}

#[test]
fn a_schema_with_project_path_and_no_required_list_gains_one() {
    let mut registry = ToolRegistry::new();
    let def = json!({"name": "codegraph_status", "description": "s", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string", "description": "p"}}}});
    registry.register(Box::new(SchemaTool(def)));
    assert_eq!(
        registry.definitions()[0]["inputSchema"]["required"],
        json!(["projectPath"])
    );
}

#[test]
fn a_schema_that_already_requires_it_or_lacks_it_is_untouched() {
    let mut registry = ToolRegistry::new();
    let already = json!({"name": "codegraph_node", "description": "n", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string", "description": "p"}}, "required": ["projectPath", "symbol"]}});
    registry.register(Box::new(SchemaTool(already.clone())));
    registry.register(Box::new(FailingTool));
    let defs = registry.definitions();
    assert_eq!(defs[0], already);
    assert_eq!(defs[1], FailingTool.definition());
}

#[test]
fn listing_never_changes_the_tools_own_definition() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_explore"));
    let _ = registry.definitions();
    let again = registry.definitions();
    assert_eq!(
        again[0]["inputSchema"]["required"],
        json!(["query", "projectPath"])
    );
    assert_eq!(
        registry.get("codegraph_explore").unwrap().definition()["inputSchema"]["required"],
        json!(["query"])
    );
}
