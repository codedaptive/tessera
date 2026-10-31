//! Worktree awareness against real git: the listing with HEADs, common dirs, a borrowed index, a nested clone, and
//! the nearest indexed sibling by real commit distance.

use std::fs;

use tessera::sync::{
    detect_worktree_index_mismatch, git_common_dir, git_worktree_root, list_git_worktrees, nested_repository_below,
    pick_nearest_indexed_sibling, GitCommitDistance, SiblingIndex, SystemGit,
};

use crate::support::{git, temp_tree, write};

#[test]
fn lists_worktrees_and_picks_the_nearest_indexed_sibling() {
    let tree = temp_tree("worktree-real");
    let main = tree.root.join("main");
    fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    for n in 1..=3 {
        write(&main, "a.rs", &format!("fn a() {{ {n} }}"));
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", &format!("c{n}")]);
    }
    git(&main, &["worktree", "add", "-q", "--detach", "../near", "HEAD~1"]);
    git(&main, &["worktree", "add", "-q", "--detach", "../far", "HEAD~2"]);
    git(&main, &["worktree", "add", "-q", "--detach", "../new", "HEAD"]);
    let entries = list_git_worktrees(&SystemGit, &main).unwrap();
    let paths: Vec<_> = entries.iter().map(|e| e.path.clone()).collect();
    // git lists the main checkout first, then the linked worktrees in its own order (by name).
    assert_eq!(paths, [main.clone(), tree.root.join("far"), tree.root.join("near"), tree.root.join("new")]);
    assert!(entries.iter().all(|e| e.head.as_ref().is_some_and(|h| h.len() == 40)));
    assert_eq!(git_common_dir(&SystemGit, &tree.root.join("new")), Some(main.join(".git")));
    assert_eq!(git_worktree_root(&SystemGit, &tree.root.join("near")), Some(tree.root.join("near")));

    let siblings: Vec<SiblingIndex> = entries
        .iter()
        .map(|e| SiblingIndex { worktree: e.path.clone(), commit: e.head.clone(), indexed: e.path != main })
        .collect();
    let distance = GitCommitDistance { git: &SystemGit, dir: main.clone() };
    let picked = pick_nearest_indexed_sibling(&tree.root.join("new"), &siblings, &distance);
    assert_eq!(picked, Some(tree.root.join("near")), "main is nearer still but has no index");
}

#[test]
fn a_borrowed_index_is_flagged_and_a_nested_clone_is_not() {
    let tree = temp_tree("worktree-borrowed");
    let main = tree.root.clone();
    git(&main, &["init", "-q"]);
    write(&main, "a.rs", "fn a() {}");
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "one"]);
    git(&main, &["worktree", "add", "-q", ".claude/worktrees/x"]);
    let wt = main.join(".claude/worktrees/x");
    let mismatch = detect_worktree_index_mismatch(&SystemGit, &wt, &main).expect("borrowed");
    assert_eq!((mismatch.worktree_root, mismatch.index_root), (wt.clone(), main.clone()));

    let clone = main.join("vendor/lib");
    fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q"]);
    assert_eq!(detect_worktree_index_mismatch(&SystemGit, &clone, &main), None);
    let nested = nested_repository_below(&SystemGit, &clone.join("src/x.rs"), &main).expect("nested");
    assert_eq!(nested.rel_path, "vendor/lib");
    assert_eq!(nested_repository_below(&SystemGit, &wt, &main), None, "a linked worktree is the same repository");
}
