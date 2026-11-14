use super::{blast_definition, handle_blast, BlastTool};
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{SessionCall, Tool, ToolCall};
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use ::tool_support::registry::ProjectTool;
use serde_json::json;
use std::sync::{Arc, Mutex};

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
    properties.insert("fresh".into(), json!({"type":"boolean", "description":"Wait (bounded) until the index matches the working tree, then answer; ends a successful answer with a Checkpoint line."}));
    properties.insert("checkpoint".into(), json!({"type":"boolean", "description":"End the answer with a Checkpoint line without waiting: git HEAD, whether the working tree has uncommitted changes (dirty=unknown when it has, until their hash is served), and how many files the index has not caught up with."}));
    assert_eq!(tool.definition(), expected);
}

// Real git repositories and a real store: integration (rule 11).
mod integration {
    use super::*;

    #[test]
    fn blast_bare_call_and_builder_session_use_their_own_index_selection() {
        let tmp = TempDir::new("blast-builder-selection");
        let outer = init_repo(&tmp.join("outer"));
        Store::open_writer(&database_path(&outer))
            .unwrap()
            .close()
            .unwrap();
        let inner = init_repo(&outer.join("inner"));
        let path = inner.join("src/missing");
        let tool = BlastTool {
            project: ProjectTool {
                name: "codegraph_blast",
                definition: blast_definition,
                answer: handle_blast,
                worktree_notice: true,
            },
        };
        for builder in [None, Some(false), Some(true)] {
            let opener: ProjectOpener = Arc::new(open_indexed_project);
            let projects = Arc::new(OpenProjects::new(opener, None));
            let call = ToolCall {
                project_path: path.clone(),
                focus: vec![],
                args: json!({}).as_object().unwrap().clone(),
                anchor: RepoAnchor {
                    launch_dir: outer.clone(),
                    root: outer.clone(),
                    common_dir: None,
                },
                projects: projects.clone(),
            };
            let slot = Mutex::new(None);
            let allowlist = ToolAllowlist::default();
            let result = match builder {
                None => tool.call(&call),
                Some(has_builder) => tool.call_in_session(
                    &call,
                    &SessionCall::new(&slot, has_builder, &allowlist),
                ),
            }
            .unwrap();
            if builder == Some(true) {
                assert!(result.content[0]
                    .text
                    .starts_with(&format!("The project at {} isn't indexed", path.display())));
                assert!(projects.roots().is_empty());
            } else {
                assert_eq!(projects.roots(), [outer.clone()]);
            }
        }
    }
}
