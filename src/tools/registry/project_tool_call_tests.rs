use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Map, Value};

use crate::server::anchor::RepoAnchor;
use crate::server::projects::{open_fake_project, OpenProjects, ProjectOpener};
use crate::server::protocol::{ToolCall, ToolResult};
use crate::shared::test_support::TempDir;
use crate::shared::Language;
use crate::tools::project::open_indexed_project;
use crate::tools::project::test_project::TestProject;

use super::tool_registry::tool_registry;

/// A call of `tool` on `path` with `args`, in a session anchored (outside git) at `anchor`, over `projects`.
fn call(
    tool: &str,
    path: &Path,
    anchor: &Path,
    args: Value,
    projects: Arc<OpenProjects>,
) -> Result<ToolResult, String> {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    let call = ToolCall {
        project_path: path.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor {
            launch_dir: anchor.to_path_buf(),
            root: anchor.to_path_buf(),
            common_dir: None,
        },
        projects,
    };
    tool_registry().get(tool).expect("the tool").call(&call)
}

fn indexed() -> Arc<OpenProjects> {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(OpenProjects::new(opener, None))
}

fn text(result: &ToolResult) -> &str {
    &result.content[0].text
}

#[test]
fn answers_from_the_nearest_index_through_the_servers_table() {
    let project = TestProject::new("tool-call", &[("src/a.rs", Language::Rust, 2)], false);
    let projects = indexed();
    let inside = project.root().join("src");
    let status = call(
        "codegraph_status",
        &inside,
        project.root(),
        json!({}),
        projects.clone(),
    )
    .unwrap();
    assert!(text(&status).starts_with("**CodeGraph Status**\n\n**Files indexed:** 1\n"));
    let files = call(
        "codegraph_files",
        &inside,
        project.root(),
        json!({"format": "flat"}),
        projects.clone(),
    )
    .unwrap();
    assert_eq!(
        text(&files),
        "**Files (1)**\n\n- src/a.rs (rust, 2 symbols)"
    );
    assert_eq!(projects.roots(), [project.root().to_path_buf()]);
}

#[test]
fn no_index_is_the_not_indexed_text_and_opens_nothing() {
    let dir = TempDir::new("tool-call-none");
    let projects = indexed();
    let result = call(
        "codegraph_files",
        &dir.path,
        &dir.path,
        json!({}),
        projects.clone(),
    )
    .unwrap();
    assert!(!result.is_error);
    assert!(text(&result).starts_with(&format!(
        "The project at {} isn't indexed",
        dir.path.display()
    )));
    assert!(projects.roots().is_empty());
}

#[test]
fn an_index_outside_the_anchor_is_refused_before_anything_else() {
    let project = TestProject::new("tool-call-outside", &[("a.rs", Language::Rust, 1)], false);
    let elsewhere = PathBuf::from("/nonexistent-anchor");
    let result = call(
        "codegraph_files",
        project.root(),
        &elsewhere,
        json!({"path": 5}),
        indexed(),
    )
    .unwrap();
    assert!(!result.is_error);
    assert!(text(&result).starts_with("This codegraph session answers only for the repository"));
}

#[test]
fn a_bad_path_argument_is_refused_before_the_index_is_looked_for() {
    let dir = TempDir::new("tool-call-bad-path");
    let result = call(
        "codegraph_files",
        &dir.path,
        &dir.path,
        json!({"pattern": []}),
        indexed(),
    )
    .unwrap();
    assert!(result.is_error);
    assert_eq!(text(&result), "Error: pattern must be a string");
}

#[test]
fn an_index_that_will_not_open_is_the_database_open_failure() {
    let project = TestProject::new("tool-call-broken", &[("a.rs", Language::Rust, 1)], false);
    std::fs::write(
        project.root().join(".codegraph/tessera.db"),
        b"not a database",
    )
    .unwrap();
    let result = call(
        "codegraph_status",
        project.root(),
        project.root(),
        json!({}),
        indexed(),
    )
    .unwrap();
    assert!(result.is_error);
    assert!(text(&result).starts_with("Error: Could not open the CodeGraph database at "));
    assert!(text(&result).ends_with(
        "\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above \
         on to the user."
    ));
}

#[test]
fn a_table_given_another_opener_is_a_fault() {
    let project = TestProject::new("tool-call-fake", &[("a.rs", Language::Rust, 1)], false);
    let fake = Arc::new(OpenProjects::new(open_fake_project(), None));
    let err = call(
        "codegraph_status",
        project.root(),
        project.root(),
        json!({}),
        fake,
    )
    .unwrap_err();
    assert!(err.contains("not an indexed project"), "{err}");
}

#[test]
fn the_definition_is_the_handlers() {
    let registry = tool_registry();
    let tool = registry.get("codegraph_status").unwrap();
    assert_eq!(tool.name(), "codegraph_status");
    assert_eq!(
        tool.definition()["inputSchema"]["properties"]
            .as_object()
            .map(Map::len),
        Some(1)
    );
}
