//! Sync integration tests for seeding from a sibling worktree.

use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{mpsc, Arc}, time::Duration};
use repo_state::git::temp_dir;
use serde_json::json;
use store::{location::{code_graph_dir, database_path, is_initialized}, Store};
use ::builder::{BuilderService, SeedOutcome};
use ::builder::registry::{registered_project_of, PROJECT_FLAG_SEEDED};
use ::builder::seed::{seed_from_sibling, SeedError};

use crate::builder_service_support::{in_process, options, JobLines};
use crate::support::{git, temp_tree, write, TempTree};

fn worktrees(name: &str) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q"]);
    write(&source, "file.rs", "fn fixture() {}\n");
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
    (tree, source, target)
}

fn index(root: &Path) {
    let store = Store::open_writer(&database_path(root)).unwrap();
    store.set_metadata("fixture", "value", 1).unwrap();
    store.close().unwrap();
    assert!(is_initialized(root));
}

#[test]
fn zit_seed_worktree_seeded_over_wire() {
    let (tree, source, target) = worktrees("seed-wire");
    index(&source);
    let state = tree.root.join("state");
    let (mut wire, jobs, serving) = in_process(&state);
    let root = target.to_str().unwrap();
    let reply = wire.request("seedWorktree", json!({ "projectPath": root }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"], json!({ "kind": "seeded", "root": root }));
    assert!(is_initialized(&target));
    let record = registered_project_of(&state, &target).unwrap();
    assert_eq!(record.root, root);
    assert_ne!(record.flags & PROJECT_FLAG_SEEDED, 0);
    assert!(jobs.ended_ok("seed", root));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_seed_worktree_already_indexed() {
    let (tree, _source, target) = worktrees("seed-already-indexed");
    index(&target);
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    assert_eq!(service.seed_worktree(&target), SeedOutcome::AlreadyIndexed {
        root: target.to_str().unwrap().to_owned(),
    });
    assert!(!jobs.all().iter().any(|line| line.contains(" job start seed ")));
    service.stop(Duration::from_secs(60));
}

#[test]
fn zit_seed_worktree_no_indexed_sibling() {
    let (tree, _source, target) = worktrees("seed-no-sibling");
    let (send, _messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let service = BuilderService::start(options(&tree.root.join("state"), send, jobs.clone())).unwrap();
    assert_eq!(service.seed_worktree(&target), SeedOutcome::NoSibling);
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
    assert!(!is_initialized(&target));
    service.stop(Duration::from_secs(60));
}

#[test]
fn zit_seed_worktree_failed_over_wire() {
    let (tree, source, target) = worktrees("seed-failed");
    index(&source);
    let ignore = code_graph_dir(&source).join(".gitignore");
    if ignore.exists() {
        std::fs::remove_file(&ignore).unwrap();
    }
    std::fs::create_dir(&ignore).unwrap();
    assert!(is_initialized(&source));
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("seedWorktree", json!({ "projectPath": target.to_str().unwrap() }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["kind"], "failed");
    assert!(reply["result"]["message"].as_str().is_some_and(|message| !message.is_empty()));
    assert!(jobs.all().iter().any(|line| line.contains(" job start seed ")));
    assert!(!jobs.all().iter().any(|line| line.contains(" job start cold-build ")));
    assert!(!is_initialized(&target));
    wire.close();
    serving.join().unwrap();
}

fn snapshot(dir: &Path) -> BTreeMap<std::ffi::OsString, Vec<u8>> {
    std::fs::read_dir(dir).unwrap().map(|entry| {
        let entry = entry.unwrap();
        (entry.file_name(), std::fs::read(entry.path()).unwrap())
    }).collect()
}

#[test]
fn rit_s124_seed_rejects_indexed_target_without_changing_any_target_files() {
    let root = temp_dir("seed-target-taken");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    for path in [&source, &target] {
        let store = Store::open_writer(&database_path(path)).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
    }
    let dir = code_graph_dir(&target);
    std::fs::write(dir.join("foreign"), b"foreign").unwrap();
    let before = snapshot(&dir);
    assert_eq!(seed_from_sibling(&target, &source, None), Err(SeedError::TargetTaken(target.clone())));
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn rit_s124_seed_failure_keeps_preexisting_target_files() {
    let root = temp_dir("seed-failure-existing");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    let source_db = database_path(&source);
    std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
    std::fs::write(source_db, b"not a database").unwrap();
    let dir = code_graph_dir(&target);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join(".gitignore"), b"user ignore").unwrap();
    std::fs::write(dir.join("foreign"), b"foreign").unwrap();
    let before = snapshot(&dir);
    assert!(seed_from_sibling(&target, &source, None).is_err());
    assert_eq!(snapshot(&dir), before);
}

#[test]
fn rit_s124_seed_failure_removes_new_empty_data_directory() {
    let root = temp_dir("seed-failure-new");
    let source = root.join("source");
    let target = root.join("target");
    std::fs::create_dir(&source).unwrap();
    std::fs::create_dir(&target).unwrap();
    let source_db = database_path(&source);
    std::fs::create_dir_all(source_db.parent().unwrap()).unwrap();
    std::fs::write(source_db, b"not a database").unwrap();
    assert!(seed_from_sibling(&target, &source, None).is_err());
    assert!(!code_graph_dir(&target).exists());
}
