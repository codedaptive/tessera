//! `tool_registry`: the tools the server serves.

use crate::server::protocol::ToolRegistry;
use crate::tools::handlers::files::{files_definition, handle_files};
use crate::tools::handlers::status::{handle_status, status_definition};

use super::project_tool::ProjectTool;

/// Every tool the tools lane has, in the fork's listing order, for the CLI's `serve` to hand the server. Each is a
/// `ProjectTool`, so the server's table must open projects with `tools::project::open_indexed_project`.
pub fn tool_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(ProjectTool {
        name: "codegraph_status",
        definition: status_definition,
        answer: handle_status,
        worktree_notice: false,
    }));
    registry.register(Box::new(ProjectTool {
        name: "codegraph_files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: true,
    }));
    registry
}
