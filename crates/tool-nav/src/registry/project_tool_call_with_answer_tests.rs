use std::sync::Arc;
use serde_json::json;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolResult;
use ::shared::Language;
use ::tool_support::project::open_indexed_project;
use ::tool_support::project::test_project::TestProject;
use crate::handlers::files::files_definition;
use crate::handlers::files::handle_files;
use ::tool_support::registry::project_tool::ProjectTool;

#[test]
fn the_shared_path_preserves_typed_capture_and_overwrites_wire_focus() {
    let fixture = TestProject::new("captured-project-answer", &[("src/a.rs", Language::Rust, 1)], false);
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(), focus: vec!["src/inside".into()],
        args: json!({"__cgSessionFocus":["src/forged"]}).as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: fixture.root().to_path_buf(), root: fixture.root().to_path_buf(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool { name: "codegraph_files", definition: files_definition, answer: handle_files, worktree_notice: true };
    let mut captured = None;
    let result = tool.call_with_answer(&call, false, |_, args, _| {
        captured = Some(args["__cgSessionFocus"].clone());
        ToolResult::text("captured answer")
    }).unwrap();
    assert_eq!(captured, Some(json!(["src/inside"])));
    assert_eq!(result.content[0].text, "captured answer");
}

/// One indexed file, `src/a.rs`, that TestProject records but never writes, in a temp folder outside any git
/// work tree.
fn one_record_project(label: &str) -> TestProject {
    TestProject::new(label, &[("src/a.rs", Language::Rust, 1)], false)
}

fn call_files(fixture: &TestProject, args: serde_json::Value, answer: ToolResult) -> ToolResult {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: fixture.root().to_path_buf(), focus: vec![],
        args: args.as_object().unwrap().clone(),
        anchor: RepoAnchor { launch_dir: fixture.root().to_path_buf(), root: fixture.root().to_path_buf(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let tool = ProjectTool { name: "codegraph_files", definition: files_definition, answer: handle_files, worktree_notice: true };
    tool.call_with_answer(&call, false, |_, _, _| answer).unwrap()
}

#[test]
fn a_requested_checkpoint_ends_the_answer_with_the_projects_checkpoint_line() {
    // The temp folder is outside git, so the revision and dirty-path reads fail: head=none, dirty=none. The index
    // records src/a.rs and nothing is on disk, so that one record counts as removed: pending=1, hence fresh=no.
    // The served path runs the real bounded measurement, and one that runs past its bound truthfully answers
    // unknown, so on a loaded machine pending=unknown is the other correct line; either way the footer is there.
    let fixture = one_record_project("checkpoint-footer");
    let result = call_files(&fixture, json!({"checkpoint": true}), ToolResult::text("old"));
    let text = result.content[0].text.as_str();
    assert!(
        text == "old\n\nCheckpoint: head=none dirty=none pending=1 fresh=no"
            || text == "old\n\nCheckpoint: head=none dirty=none pending=unknown fresh=no",
        "{text:?}"
    );
}

#[test]
fn without_checkpoint_the_answer_is_unchanged() {
    let fixture = one_record_project("checkpoint-absent");
    let result = call_files(&fixture, json!({}), ToolResult::text("old"));
    assert_eq!(result.content[0].text, "old");
}

#[test]
fn an_error_answer_gets_no_checkpoint_line() {
    let fixture = one_record_project("checkpoint-error");
    let result = call_files(&fixture, json!({"checkpoint": true}), ToolResult { is_error: true, ..ToolResult::text("bad") });
    assert_eq!(result.content[0].text, "bad");
}
