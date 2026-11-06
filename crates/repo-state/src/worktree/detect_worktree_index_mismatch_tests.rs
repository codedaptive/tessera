use std::path::{Path, PathBuf};

use super::{detect_worktree_index_mismatch, WorktreeIndexMismatch};
use crate::git::fake_git::not_a_repository;
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

/// `trees` are (working-tree root, common dir) pairs, innermost first; git answers for the first root a cwd is in.
fn fake(trees: Vec<(PathBuf, PathBuf)>) -> FakeGit<impl Fn(&Path, &[&str]) -> GitAnswer> {
    FakeGit::new(move |cwd: &Path, args: &[&str]| {
        let Some((root, common)) = trees.iter().find(|(root, _)| cwd.starts_with(root)) else {
            return not_a_repository();
        };
        match args {
            ["rev-parse", "--show-toplevel"] => GitAnswer::Ok(root.display().to_string()),
            ["rev-parse", "--git-common-dir"] => GitAnswer::Ok(common.display().to_string()),
            _ => GitAnswer::Unavailable,
        }
    })
}

struct Layout {
    base: crate::git::test_dir::TestDir,
    main: PathBuf,
    worktree: PathBuf,
}

/// A main checkout with a linked worktree inside it (`.claude/worktrees/x`), both sharing `main/.git`.
fn layout(name: &str) -> Layout {
    let base = temp_dir(name);
    let main = base.join("main");
    let worktree = main.join(".claude/worktrees/x");
    std::fs::create_dir_all(main.join(".git")).unwrap();
    std::fs::create_dir_all(main.join("src")).unwrap();
    std::fs::create_dir_all(&worktree).unwrap();
    Layout { base, main, worktree }
}

#[test]
fn flags_a_worktree_borrowing_the_main_checkout_index() {
    let l = layout("mismatch-borrow");
    let git = fake(vec![(l.worktree.clone(), l.main.join(".git")), (l.main.clone(), l.main.join(".git"))]);
    let found = detect_worktree_index_mismatch(&git, &l.worktree, &l.main);
    assert_eq!(found, Some(WorktreeIndexMismatch { worktree_root: l.worktree.clone(), index_root: l.main.clone() }));
}

#[test]
fn nothing_when_the_index_is_in_the_same_tree_or_a_subfolder_of_it() {
    let l = layout("mismatch-same");
    let git = fake(vec![(l.worktree.clone(), l.main.join(".git")), (l.main.clone(), l.main.join(".git"))]);
    assert_eq!(detect_worktree_index_mismatch(&git, &l.worktree, &l.worktree), None);
    assert_eq!(detect_worktree_index_mismatch(&git, &l.main.join("src"), &l.main), None);
}

#[test]
fn nothing_outside_a_repository_or_for_a_plain_index_folder() {
    let l = layout("mismatch-plain");
    let git = fake(vec![(l.main.clone(), l.main.join(".git"))]);
    assert_eq!(detect_worktree_index_mismatch(&git, &l.base, &l.main), None);
    // The base folder holds an index but is no working-tree root: an ancestor, not a borrowed tree.
    assert_eq!(detect_worktree_index_mismatch(&git, &l.main, &l.base), None);
    // A subfolder of the tree is not its root either.
    assert_eq!(detect_worktree_index_mismatch(&git, &l.main, &l.main.join("src")), None);
}

#[test]
fn nothing_for_a_nested_repository_the_parent_index_covers() {
    let l = layout("mismatch-nested");
    let nested = l.main.join("vendor/lib");
    std::fs::create_dir_all(nested.join(".git")).unwrap();
    let git = fake(vec![(nested.clone(), nested.join(".git")), (l.main.clone(), l.main.join(".git"))]);
    assert_eq!(detect_worktree_index_mismatch(&git, &nested, &l.main), None);
}

#[test]
fn still_flags_when_a_common_dir_is_unknown() {
    let l = layout("mismatch-unknown-common");
    let wt = l.worktree.clone();
    let main = l.main.clone();
    let git = FakeGit::new(move |cwd: &Path, args: &[&str]| match args {
        ["rev-parse", "--show-toplevel"] if cwd.starts_with(&wt) => GitAnswer::Ok(wt.display().to_string()),
        ["rev-parse", "--show-toplevel"] => GitAnswer::Ok(main.display().to_string()),
        _ => GitAnswer::Unavailable,
    });
    assert!(detect_worktree_index_mismatch(&git, &l.worktree, &l.main).is_some());
}
