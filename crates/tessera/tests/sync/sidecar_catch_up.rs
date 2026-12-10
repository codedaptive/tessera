//! Catch-up keeps a folded or seeded worktree's search sidecar without a whole-corpus rebuild.

use std::path::Path;

use ::builder::seed::seed_from_sibling;
use ::index::overlay::sync_base;
use ::index::project_index::open_hold_search;
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::GitVcs;
use ::search::search::corpus::{search_sidecar_path, SearchWriter};
use ::store::location::DEFAULT_CODEGRAPH_DIR;
use ::store::{location::database_path, Store};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

fn indexed_repo(root: &Path) {
    for (path, body) in [
        ("edit.rs", "pub fn edit() {}\n"),
        ("one.rs", "pub fn one() {}\n"),
        ("two.rs", "pub fn two() {}\n"),
        ("three.rs", "pub fn three() {}\n"),
    ] {
        write(root, path, body);
    }
    git(root, &["init", "-q"]);
    write(root, ".git/info/exclude", &format!("{DEFAULT_CODEGRAPH_DIR}/\n"));
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    let head = git(root, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(root)).unwrap();
    let options = IndexOptions { git: Some(&vcs), resolve: false, ..IndexOptions::default() };
    assert!(index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    let (writer, warning) = open_hold_search(&store, &database_path(root));
    assert!(warning.is_none(), "{warning:?}");
    assert_eq!(writer.unwrap().stamped().unwrap(), Some(store.revision().unwrap()));
    store.close().unwrap();
}

fn base_files(root: &Path) -> Vec<String> {
    let db = database_path(root);
    let stem = search_sidecar_path(&db).file_stem().unwrap().to_string_lossy().into_owned();
    let prefix = format!("{stem}-base-");
    let mut files: Vec<_> = std::fs::read_dir(db.parent().unwrap()).unwrap().map(|entry| {
        entry.unwrap().file_name().to_string_lossy().into_owned()
    }).filter(|name| name.starts_with(&prefix) && name.ends_with(".db")).collect();
    files.sort();
    files
}

#[test]
fn zit_a_folded_one_file_catch_up_leaves_the_sidecar_stamped_and_a_reopen_does_not_rebuild() {
    let tree = temp_tree("sidecar-fold");
    let root = tree.root.join("repo");
    indexed_repo(&root);
    let before = base_files(&root);
    assert!(!before.is_empty());
    write(&root, "edit.rs", "pub fn edited() {}\n");
    // Committed, so HEAD moves and the catch-up folds the one landed file; at an unmoved HEAD it is the whole-tree sync.
    git(&root, &["commit", "-q", "-am", "edit"]);

    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: false, ..IndexOptions::default() };
    let (mut search, warning) = open_hold_search(&store, &db);
    assert!(warning.is_none(), "{warning:?}");
    let result = sync_base(&root, &store, &mut search, &vcs, &options, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["edit.rs"]);
    assert!(result.added.is_empty() && result.removed.is_empty());
    assert_eq!(result.files_checked, 1);
    assert_eq!(result.extraction.files_discovered, 1);
    assert_eq!(base_files(&root), before, "catch-up rebuilt the sidecar");
    assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(store.revision().unwrap()), "fold stamp");

    drop(search);
    let (reopened, warning) = open_hold_search(&store, &db);
    assert!(warning.is_none(), "{warning:?}");
    assert!(reopened.is_some());
    assert_eq!(base_files(&root), before, "reopening rebuilt the sidecar");

    let builder_root = tree.root.join("builder-repo");
    indexed_repo(&builder_root);
    let builder_before = base_files(&builder_root);
    assert!(!builder_before.is_empty());
    write(&builder_root, "edit.rs", "pub fn edited() {}\n");
    let root_text = builder_root.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("ensure", json!({ "projectPath": root_text }));
    assert_eq!(reply["result"]["kind"], "ready", "{reply}");
    assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
    assert!(jobs.wait_ended_ok("catch-up", root_text), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
    let builder_db = database_path(&builder_root);
    let builder_store = Store::open_reader(&builder_db).unwrap();
    assert!(!builder_store.nodes_by_name("edited").unwrap().is_empty());
    assert_eq!(base_files(&builder_root), builder_before, "builder catch-up rebuilt the sidecar");
    assert_eq!(SearchWriter::open(&builder_db).unwrap().stamped().unwrap(), Some(builder_store.revision().unwrap()));
}

#[test]
fn zit_a_seeded_worktrees_first_catch_up_does_not_rebuild_the_sidecar() {
    let tree = temp_tree("sidecar-seed");
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    indexed_repo(&source);
    let before = base_files(&source);
    assert!(!before.is_empty());
    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    seed_from_sibling(&target, &source, None, None).unwrap();
    assert!(search_sidecar_path(&database_path(&target)).is_file(), "seed did not copy the sidecar");
    assert_eq!(base_files(&target), before, "seed did not copy the sidecar base");
    write(&target, "edit.rs", "pub fn edited() {}\n");

    let root = target.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"]["kind"], "ready", "{reply}");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();

    let db = database_path(&target);
    let store = Store::open_reader(&db).unwrap();
    assert!(!store.nodes_by_name("edited").unwrap().is_empty());
    assert_eq!(base_files(&target), before, "first catch-up rebuilt the sidecar");
    assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.revision().unwrap()));
}
