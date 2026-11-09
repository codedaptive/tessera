//! The git sync hooks in real repositories: git's own answer for the hooks folder, `core.hooksPath`, and a
//! linked worktree sharing the main checkout's hooks. Hook operations use PatientGit's 60 s hang guard to allow
//! for machine load, rather than SystemGit's 5 s production bound.

use std::fs;

use ::index::install_git_sync_hook;
use ::index::is_git_repo;
use ::index::is_sync_hook_installed;
use ::index::remove_git_sync_hook;
use ::index::DEFAULT_SYNC_HOOKS;

use crate::support::{git, temp_tree, write, PatientGit};

#[test]
fn installs_into_the_repos_hooks_and_removes_cleanly() {
    let tree = temp_tree("hooks-real");
    git(&tree.root, &["init", "-q"]);
    assert!(is_git_repo(&PatientGit, &tree.root));
    let result = install_git_sync_hook(&PatientGit, &tree.root, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
    assert_eq!(result.hooks_dir, Some(tree.root.join(".git/hooks")));
    assert!(is_sync_hook_installed(&PatientGit, &tree.root, &DEFAULT_SYNC_HOOKS));
    remove_git_sync_hook(&PatientGit, &tree.root, &DEFAULT_SYNC_HOOKS);
    assert!(!tree.root.join(".git/hooks/post-commit").exists());
    assert!(!is_sync_hook_installed(&PatientGit, &tree.root, &DEFAULT_SYNC_HOOKS));
}

#[test]
fn honours_core_hooks_path() {
    let tree = temp_tree("hooks-path");
    git(&tree.root, &["init", "-q"]);
    git(&tree.root, &["config", "core.hooksPath", "custom-hooks"]);
    let result = install_git_sync_hook(&PatientGit, &tree.root, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.hooks_dir, Some(tree.root.join("custom-hooks")));
    assert!(tree.root.join("custom-hooks/post-merge").exists());
    assert!(!tree.root.join(".git/hooks/post-merge").exists());
}

#[test]
fn a_linked_worktree_uses_the_shared_hooks_folder() {
    let tree = temp_tree("hooks-worktree");
    let main = tree.root.join("main");
    fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    write(&main, "a.rs", "fn a() {}");
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "one"]);
    git(&main, &["worktree", "add", "-q", "../wt"]);
    let wt = tree.root.join("wt");
    let result = install_git_sync_hook(&PatientGit, &wt, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.hooks_dir.map(|d| fs::canonicalize(d).unwrap()), Some(main.join(".git/hooks")));
    let text = fs::read_to_string(main.join(".git/hooks/post-commit")).unwrap();
    assert!(text.contains(&format!("# codegraph-root: {}\n", wt.display())), "{text}");
}

#[test]
fn outside_a_repository_nothing_is_written() {
    let tree = temp_tree("hooks-none");
    assert!(!is_git_repo(&PatientGit, &tree.root));
    let result = install_git_sync_hook(&PatientGit, &tree.root, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("not a git repository"));
}
