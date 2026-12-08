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

mod zit_stale_pin_answers_guidance {
    use super::*;

    fn check(case: &str) {
        let nodes = [node("target", NodeKind::Function, "Target", "base.rs", 1)];
        let base = TestProject::with_rows("opener-over-stale", &nodes, &[], &[file("base.rs")], false);
        let overlay = TempDir::new("opener-over-layer");
        let layer = LayeredStore::create(
            &database_path(&overlay.path),
            Box::new(Store::open_reader(&database_path(base.root())).unwrap()),
        ).unwrap();
        layer.finish_index_job(&StoreBatch::default(), &[], 0).unwrap();
        let overlay_writes = layer.write_count().unwrap();
        drop(layer);
        let writer = Store::open_writer(&database_path(base.root())).unwrap();
        let nodes = [node("later", NodeKind::Function, "Later", "later.rs", 1)];
        writer.finish_index_job(&StoreBatch { nodes: &nodes, files: &[file("later.rs")], ..StoreBatch::default() }, &[], 0).unwrap();
        writer.close().unwrap();
        let base_writes = Store::open_reader(&database_path(base.root())).unwrap().write_count().unwrap();

        let folder = overlay.path.canonicalize().unwrap().display().to_string();
        let base_folder = base.root().canonicalize().unwrap().display().to_string();
        let guidance = format!("The index layer for {folder} is being brought up to date over its base's new revision, so it has no answer yet: call again shortly.");
        let detail = format!("query not run: the index layer for {folder} is being brought up to date over its base's new revision");
        let handle = open_indexed_project_over(&overlay.path, &[base.root().to_path_buf()]).unwrap();
        let result = with_indexed_project(handle.as_ref(), |project| {
            match case {
                "callers-text" => tool_nav::handlers::callers::handle_callers::handle_callers(
                    project, json!({"symbol":"Target"}).as_object().unwrap(), None,
                ),
                "callers-json" => tool_nav::handlers::callers::handle_callers::handle_callers(
                    project, json!({"symbol":"Target","format":"json"}).as_object().unwrap(), None,
                ),
                "explore-text" => tool_explore::handlers::explore::handle_explore::handle_explore(
                    project, json!({"query":"Target"}).as_object().unwrap(), None,
                ),
                "impact-text" => tool_nav::handlers::impact::handle_impact::handle_impact(
                    project, json!({"symbol":"Target"}).as_object().unwrap(), None,
                ),
                "orphans-json" => tool_orphans::handlers::orphans::handle_orphans(
                    project, json!({"base":"main","format":"json"}).as_object().unwrap(), None,
                ),
                _ => unreachable!(),
            }
        }).unwrap();
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{case}: {answer}");
        for old in ["rebuild the overlay", "Tool execution failed"] {
            assert!(!answer.contains(old), "{case}: {answer}");
        }
        if matches!(case, "callers-json" | "orphans-json") {
            let value: serde_json::Value = serde_json::from_str(answer).unwrap();
            assert_eq!(value.as_object().unwrap().len(), 3, "{answer}");
            assert!(answer.find("\"message\"") < answer.find("\"completeness\""));
            assert!(answer.find("\"completeness\"") < answer.find("\"indexState\""));
            assert_eq!(value["message"], guidance);
            assert_eq!(value["completeness"]["complete"], false);
            assert_eq!(value["completeness"]["reasons"], json!([{ "kind": "not-run", "detail": detail }]));
            assert_eq!(value["indexState"], json!([
                { "folder": folder, "revision": null, "writes": overlay_writes },
                { "folder": base_folder, "revision": null, "writes": base_writes },
            ]));
        } else {
            let lines: Vec<_> = answer.lines().collect();
            let judged = matches!(case, "callers-text" | "impact-text");
            assert_eq!(lines.len(), if judged { 5 } else { 4 }, "{answer}");
            assert_eq!(lines[0], guidance, "{answer}");
            assert_eq!(lines[1], "", "{answer}");
            if judged {
                assert_eq!(lines[2], format!("May be missing edges: {detail}"), "{answer}");
            }
            assert_eq!(lines[lines.len() - 2], format!("Index: no revision write {overlay_writes}"), "{answer}");
            assert_eq!(lines[lines.len() - 1], format!("Index: no revision write {base_writes}"), "{answer}");
        }
    }

    macro_rules! rows {
        ($($name:ident: $case:literal),+ $(,)?) => {
            $(#[test] fn $name() { check($case); })+
        };
    }
    rows!(
        callers_text: "callers-text", callers_json: "callers-json", explore_text: "explore-text",
        impact_text: "impact-text", orphans_json: "orphans-json",
    );
}
