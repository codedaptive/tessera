use super::{blast_definition, handle_blast, BlastTool};
use ::server_core::protocol::Tool;
use ::tool_support::registry::ProjectTool;
use serde_json::json;

#[test]
fn blast_tool_name_is_codegraph_blast() {
    let tool = BlastTool {
        project: ProjectTool {
            name: "codegraph_blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    };
    assert_eq!(tool.name(), "codegraph_blast");
}

#[test]
fn blast_definition_includes_answer_checkpoint_properties() {
    let tool = BlastTool {
        project: ProjectTool {
            name: "codegraph_blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    };
    let mut expected = blast_definition();
    let properties = expected["inputSchema"]["properties"].as_object_mut().unwrap();
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Not served yet: no wait runs and no Checkpoint line is added. Pass `checkpoint: true` for the Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line without waiting: git HEAD, whether the working tree has uncommitted changes (dirty=unknown when it has, until their hash is served), and how many files the index has not caught up with."}));
    assert_eq!(tool.definition(), expected);
}
