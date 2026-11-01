//! `ProjectTool`: a handler served as the server's `Tool`.

use serde_json::Value;

use super::project_answer::ProjectAnswer;

/// One tool that answers from an indexed project: its MCP name and definition, its handler, and whether a borrowed
/// index's one-line notice goes before its answers (every tool but `codegraph_status`, which prints its own
/// warning). `impl Tool for ProjectTool` does the part of the fork's `execute` around a handler that these tools
/// need now (its `call` lists the steps); `fresh`, `checkpoint` and the staleness banner are not done yet.
pub struct ProjectTool {
    /// The MCP name.
    pub name: &'static str,
    /// The MCP definition.
    pub definition: fn() -> Value,
    /// The handler.
    pub answer: ProjectAnswer,
    /// Whether answers get `worktree_mismatch_notice` when the index is another working tree's.
    pub worktree_notice: bool,
}
