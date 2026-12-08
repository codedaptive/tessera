//! Opening indexed projects over an explicit base stack.

use serde_json::json;
use shared::test_support::TempDir;
use shared::{Language, NodeKind};
use store::location::database_path;
use store::{LayeredStore, Store, StoreBatch};
use tool_support::project::open_indexed_project::open_indexed_project;
use tool_support::project::open_indexed_project_over::open_indexed_project_over;
use tool_support::project::test_project::TestProject;
use tool_support::project::with_indexed_project::with_indexed_project;

use crate::project::{file, node};

#[test]
fn zit_plain_index_opens_as_today_with_no_stack() {
    let project = TestProject::new("opener-over-plain", &[("a.rs", Language::Rust, 2)], false);
    for handle in [
        open_indexed_project_over(project.root(), &[]).unwrap(),
        open_indexed_project(project.root()).unwrap(),
    ] {
        assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().store().counts().unwrap().nodes), Some(2));
    }
    let missing = TempDir::new("opener-over-missing");
    let Err(error) = open_indexed_project_over(&missing.path, &[]) else {
        panic!("opened a root with no index");
    };
    assert!(error.starts_with("Could not open the CodeGraph database"), "{error}");
}

#[test]
fn zit_stale_pin_answers_stale_layers_words() {
    let nodes = [node("target", NodeKind::Function, "Target", "base.rs", 1)];
    let base = TestProject::with_rows("opener-over-stale", &nodes, &[], &[file("base.rs")], false);
    let overlay = TempDir::new("opener-over-layer");
    let layer = LayeredStore::create(
        &database_path(&overlay.path),
        Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
    ).unwrap();
    drop(layer);
    let writer = Store::open_writer(&database_path(base.root())).unwrap();
    let nodes = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
    writer.write_batch(&StoreBatch { nodes: &nodes, files: &[file("later.rs")], ..StoreBatch::default() }).unwrap();
    writer.close().unwrap();

    let handle = open_indexed_project_over(&overlay.path, &[base.root().to_path_buf()]).unwrap();
    let result = with_indexed_project(handle.as_ref(), |project| {
        tool_nav::handlers::callers::handle_callers::handle_callers(
            project, json!({"symbol":"Target"}).as_object().unwrap(), None,
        )
    }).unwrap();
    let answer = &result.content[0].text;
    assert!(answer.contains("rebuild the overlay"), "{answer}");
}
