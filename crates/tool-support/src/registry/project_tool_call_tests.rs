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
    assert_eq!(tool.definition(), json!({"name":"sample","inputSchema":{"type":"object","properties":{"query":{"type":"string"},"fresh":{"type":"boolean","description":"Not served yet: no wait runs and no Checkpoint line is added. Pass `checkpoint: true` for the Checkpoint line."},"checkpoint":{"type":"boolean","description":"End the answer with a Checkpoint line without waiting: git HEAD, whether the working tree has uncommitted changes (dirty=unknown when it has, until their hash is served), and how many files the index has not caught up with."}},"required":["query"]}}));
}
