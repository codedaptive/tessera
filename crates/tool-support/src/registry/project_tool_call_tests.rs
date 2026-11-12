use super::ProjectTool;
use crate::project::IndexedProject;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::protocol::{Tool, ToolResult};
use serde_json::{json, Map, Value};

fn definition() -> Value {
    json!({"name":"sample","inputSchema":{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}})
}

fn answer(_: &IndexedProject, _: &Map<String, Value>, _: Option<&WorktreeIndexMismatch>) -> ToolResult {
    ToolResult::text("unused")
}

#[test]
fn project_tool_definition_includes_answer_checkpoint_properties() {
    let tool = ProjectTool { name: "sample", definition, answer, worktree_notice: false };
    assert_eq!(tool.definition(), json!({"name":"sample","inputSchema":{"type":"object","properties":{"query":{"type":"string"},"fresh":{"type":"boolean","description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."},"checkpoint":{"type":"boolean","description":"End the answer with a Checkpoint line (git HEAD, hash of uncommitted changes, files the index has not caught up with) without waiting."}},"required":["query"]}}));
}
