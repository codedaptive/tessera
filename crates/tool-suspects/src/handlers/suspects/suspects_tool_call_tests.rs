use super::{handle_suspects, suspects_definition, SuspectsTool};
use server_core::protocol::Tool;
use serde_json::json;
use tool_support::registry::ProjectTool;

#[test]
fn unit_b_tool_name_and_definition_include_checkpoint_properties() {
    let tool = SuspectsTool { project: ProjectTool {
        name: "codegraph_suspects",
        definition: suspects_definition,
        answer: handle_suspects,
        worktree_notice: true,
    }};
    assert_eq!(tool.name(), "codegraph_suspects");
    let mut expected = suspects_definition();
    let properties = expected["inputSchema"]["properties"].as_object_mut().unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line without waiting: git HEAD, whether the working tree has uncommitted changes (dirty=unknown when it has, until their hash is served), and how many files the index has not caught up with."}));
    assert_eq!(tool.definition(), expected);
}
