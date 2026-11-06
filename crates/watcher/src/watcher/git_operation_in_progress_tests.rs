use super::git_operation_in_progress::git_operation_in_progress;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn a_lock_in_a_main_checkouts_git_folder() {
    let root = temp_dir("git-busy-main");
    assert!(!git_operation_in_progress(&root), "outside git");
    std::fs::create_dir(root.join(".git")).unwrap();
    assert!(!git_operation_in_progress(&root));
    std::fs::write(root.join(".git/index.lock"), "").unwrap();
    assert!(git_operation_in_progress(&root));
    std::fs::remove_file(root.join(".git/index.lock")).unwrap();
    std::fs::write(root.join(".git/HEAD.lock"), "").unwrap();
    assert!(git_operation_in_progress(&root));
}

#[test]
fn a_lock_in_the_folder_a_linked_worktree_names() {
    let base = temp_dir("git-busy-linked");
    let wt = base.join("wt");
    let gitdir = base.join("main/.git/worktrees/wt");
    std::fs::create_dir_all(&wt).unwrap();
    std::fs::create_dir_all(&gitdir).unwrap();
    std::fs::write(wt.join(".git"), format!("gitdir: {}\n", gitdir.display())).unwrap();
    assert!(!git_operation_in_progress(&wt));
    std::fs::write(gitdir.join("index.lock"), "").unwrap();
    assert!(git_operation_in_progress(&wt));
    // A relative `gitdir:` is relative to the work tree.
    std::fs::write(wt.join(".git"), "gitdir: ../main/.git/worktrees/wt\n").unwrap();
    assert!(git_operation_in_progress(&wt));
}
