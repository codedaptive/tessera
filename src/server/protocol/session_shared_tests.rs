use super::{Session, Tool, ToolCall, ToolRegistry, ToolResult};
use crate::server::allowlist::ToolAllowlist;
use crate::server::anchor::resolve_repo_anchor;
use crate::server::engine::Engine;
use crate::server::projects::{open_fake_project, OpenProjects};
use crate::shared::test_repo::{init_repo, TempDir};
use serde_json::{json, Value};
use std::sync::Arc;

/// Opens the call's project through the server's table and answers its root.
struct OpensProject;

impl Tool for OpensProject {
    fn name(&self) -> &str {
        "codegraph_explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "codegraph_explore", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let project = call.projects.open(&call.project_path)?;
        Ok(ToolResult::text(project.root().display().to_string()))
    }
}

#[test]
fn sessions_of_one_engine_share_its_projects_and_keep_their_own_scope() {
    let tmp = TempDir::new("shared");
    let repo = init_repo(&tmp.join("repo"));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(OpensProject));
    let engine = Arc::new(Engine::new(
        registry,
        OpenProjects::new(open_fake_project(), None),
    ));
    let focus = ["src/".to_string()];
    let first = Session::shared(Some(resolve_repo_anchor(&repo)), &focus, engine.clone());
    let second = Session::shared(Some(resolve_repo_anchor(&repo)), &[], engine.clone())
        .with_allowlist(ToolAllowlist::told("node"));
    assert_eq!(first.focus, ["src"]);
    assert!(second.focus.is_empty());
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "codegraph_explore", "arguments": {"projectPath": repo}}});
    let answer: Value =
        serde_json::from_str(&first.handle_line(&call.to_string()).unwrap()).unwrap();
    assert_eq!(
        answer["result"]["content"][0]["text"],
        json!(repo.display().to_string())
    );
    assert_eq!(engine.projects.roots(), vec![repo.clone()]);
    let refused: Value =
        serde_json::from_str(&second.handle_line(&call.to_string()).unwrap()).unwrap();
    assert_eq!(refused["result"]["isError"], json!(true));
}
