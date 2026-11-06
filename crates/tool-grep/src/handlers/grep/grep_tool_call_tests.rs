use super::grep_definition::grep_definition;
use super::grep_tool::GrepTool;
use super::handle_grep::handle_grep;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::Store;
use ::tool_support::project::open_indexed_project;
use ::tool_support::registry::ProjectTool;
use serde_json::json;
use std::sync::{Arc, Mutex};

#[test]
fn bare_call_and_builder_session_use_their_own_index_selection() {
    let tmp = TempDir::new("grep-builder-selection");
    let outer = init_repo(&tmp.join("outer"));
    Store::open_writer(&database_path(&outer))
        .unwrap()
        .close()
        .unwrap();
    let inner = init_repo(&outer.join("inner"));
    let path = inner.join("src/missing");
    let tool = GrepTool {
        project: ProjectTool {
            name: "codegraph_grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    };
    for builder in [None, Some(false), Some(true)] {
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let projects = Arc::new(OpenProjects::new(opener, None));
        let call = ToolCall {
            project_path: path.clone(),
            focus: vec![],
            args: json!({"pattern":"("}).as_object().unwrap().clone(),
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
                &SessionCall {
                    session_state: &slot,
                    has_builder,
                    allowlist: &allowlist,
                },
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
            assert!(result.content[0].text.contains("invalid pattern"));
        }
    }
}
