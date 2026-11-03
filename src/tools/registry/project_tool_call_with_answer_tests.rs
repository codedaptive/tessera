use std::sync::Arc;
use serde_json::json;
use crate::server::{anchor::RepoAnchor, projects::{OpenProjects, ProjectOpener}, protocol::{ToolCall, ToolResult}};
use crate::shared::Language;
use crate::tools::{project::{open_indexed_project, test_project::TestProject}, handlers::files::{files_definition, handle_files}};
use super::project_tool::ProjectTool;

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
