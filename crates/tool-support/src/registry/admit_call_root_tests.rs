use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use ::server_core::anchor::index_root_admission;
use ::server_core::protocol::ToolResult;
use ::shared::sensitive_path::validate_project_path_with_home;
use ::shared::test_support::TempDir;
use ::store::location::database_path_in;
use ::store::Store;

use super::index_root_fixture_tests::{index_at, open_table, wire_call};
use crate::handlers::error_result;
use crate::registry::admit_call_root;

/// The guidance a root outside the anchor gets, as a text answer that is not an error.
fn outside(anchor: &Path, root: &Path) -> ToolResult {
    let call = wire_call(anchor, anchor, json!({}), &open_table());
    ToolResult::text(index_root_admission(&call.anchor, root).expect("the root is outside the anchor"))
}

#[test]
fn admit_call_root_picks_and_refuses_in_fork_order() {
    let home = TempDir::new("admit-root-home");
    let project = home.join("project");
    let other = home.join("other");
    let ssh = home.join(".ssh");
    for dir in [&project, &other, &ssh] {
        fs::create_dir(dir).unwrap();
    }
    let validate = |p: &Path| validate_project_path_with_home(p, Some(&home.path));
    let ordinary = json!({"path": "src/a.rs"});
    let bad_path = json!({"path": 5});
    let sensitive = format!("Refusing to operate on sensitive directory: {}", ssh.display());
    let missing = home.join("no-such-dir");
    // `indexed` holds an index in the default folder; `indexed/sub` holds one only in the folder named `cli-data`.
    let indexed = home.join("indexed");
    let sub = indexed.join("sub");
    index_at(&indexed, &["server.rs"]);
    fs::create_dir(&sub).unwrap();
    Store::open_writer(&database_path_in(&sub, Some("cli-data"))).unwrap().close().unwrap();
    // (row, projectPath, anchor, args, cli_index_root, cli_folder, no_index_root, expected)
    let rows: [(&str, &Path, &Path, &serde_json::Value, Option<&Path>, Option<&str>, Option<&Path>, Result<Option<PathBuf>, ToolResult>); 11] = [
        ("a cli root inside anchor", &project, &project, &ordinary, Some(&project), None, None, Ok(Some(project.clone()))),
        ("b cli root outside anchor", &project, &project, &ordinary, Some(&other), None, None, Err(outside(&project, &other))),
        ("c no index, no fallback", &project, &project, &ordinary, None, None, None, Ok(None)),
        ("d no index, fallback outside anchor", &other, &project, &ordinary, None, None, Some(&other), Err(outside(&project, &other))),
        ("e sensitive projectPath", &ssh, &ssh, &ordinary, None, None, None, Err(error_result(&sensitive))),
        ("f path argument beats sensitive", &ssh, &ssh, &bad_path, None, None, None, Err(error_result("path must be a string"))),
        ("g admission beats path argument", &project, &project, &bad_path, Some(&other), None, None, Err(outside(&project, &other))),
        ("h missing projectPath with fallback is admitted", &missing, &home.path, &ordinary, None, None, Some(&missing), Ok(Some(missing.clone()))),
        ("i sensitive projectPath with fallback", &ssh, &ssh, &ordinary, None, None, Some(&ssh), Err(error_result(&sensitive))),
        ("j cli call with a named folder is admitted at the cli root", &sub, &indexed, &ordinary, Some(&sub), Some("cli-data"), None, Ok(Some(sub.clone()))),
        ("k folder without a cli root picks in the server's folder", &sub, &indexed, &ordinary, None, Some("cli-data"), None, Ok(Some(indexed.clone()))),
    ];
    let projects = open_table();
    let mut failures = Vec::new();
    for (row, path, anchor, args, cli_root, cli_folder, no_index_root, expected) in rows {
        let call = wire_call(path, anchor, args.clone(), &projects);
        let actual = admit_call_root(&call, true, cli_root, cli_folder, no_index_root, &["path", "pattern"], validate);
        if actual != expected {
            failures.push(format!("{row}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(projects.roots().is_empty(), "admission opened a project");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
