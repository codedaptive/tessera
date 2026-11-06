//! Test-only: a machine server of this release in the test process, serving two fake tools.

use ::server_host::daemon::Daemon;
use ::server_host::daemon::ServerPaths;
use ::server_host::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;
use serde_json::{json, Value};
use std::path::Path;

/// `codegraph_explore`: echoes the call's `projectPath` and arguments as text.
struct Echo;

impl Tool for Echo {
    fn name(&self) -> &str {
        "codegraph_explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "codegraph_explore", "description": "Echo.", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let echo = json!({"projectPath": call.project_path, "args": call.args});
        Ok(ToolResult::text(echo.to_string()))
    }
}

/// `codegraph_node`: answers every call with `isError: true`.
struct Refuses;

impl Tool for Refuses {
    fn name(&self) -> &str {
        "codegraph_node"
    }
    fn definition(&self) -> Value {
        json!({"name": "codegraph_node", "description": "Refuses.", "inputSchema": {"type": "object", "properties": {}}})
    }
    fn call(&self, _call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult {
            is_error: true,
            ..ToolResult::text("refused".to_string())
        })
    }
}

/// A server of `version` for the state dir `state` (created when missing), serving `codegraph_explore` and
/// `codegraph_node`.
pub fn start(state: &Path, version: &str) -> Daemon {
    std::fs::create_dir_all(state).unwrap();
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
    registry.register(Box::new(Refuses));
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let paths = ServerPaths::for_state_dir(state).unwrap();
    Daemon::start(&paths, engine, version, None).unwrap()
}
