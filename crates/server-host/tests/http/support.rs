//! A test `HttpShared`: an engine with two fake tools, no process allowlist, pid 4242.

use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{Tool, ToolCall, ToolRegistry, ToolResult};
use ::server_host::engine::Engine;
use ::server_host::http::{HttpRequest, HttpSessions, HttpShared};
use serde_json::{json, Value};
use std::sync::Arc;

struct Named(&'static str);

impl Tool for Named {
    fn name(&self) -> &str {
        self.0
    }
    fn definition(&self) -> Value {
        json!({"name": self.0, "inputSchema": {"type": "object"}})
    }
    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text("called"))
    }
}

pub fn test_shared() -> HttpShared {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Named("codegraph_explore")));
    registry.register(Box::new(Named("codegraph_status")));
    HttpShared {
        engine: Arc::new(Engine::new(registry, OpenProjects::new(open_fake_project(), None))),
        process_tools: None,
        sessions: HttpSessions::default(),
        server_pid: 4242,
    }
}

/// A request with `headers` and `body`.
pub fn request(method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> HttpRequest {
    HttpRequest {
        method: method.to_string(),
        path: path.to_string(),
        headers: headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(),
        body: body.as_bytes().to_vec(),
    }
}
