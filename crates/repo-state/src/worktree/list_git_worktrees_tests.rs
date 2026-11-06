use std::path::Path;

use super::{list_git_worktrees, GitWorktreeEntry};
use crate::git::fake_git::not_a_repository;
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

#[test]
fn parses_each_block_with_its_head_and_a_bare_entry_without_one() {
    let dir = temp_dir("worktree-list");
    std::fs::create_dir(dir.join("main")).unwrap();
    let porcelain = format!(
        "worktree {base}/bare.git\r\nbare\r\n\r\nworktree {base}/main\nHEAD 1111aaaa\nbranch refs/heads/main\n\n\
         worktree {base}/gone\nHEAD 2222bbbb\ndetached\nprunable gitdir file points to non-existent location\n",
        base = dir.display()
    );
    let git = FakeGit::new(move |_: &Path, _: &[&str]| GitAnswer::Ok(porcelain.trim().to_string()));
    let entries = list_git_worktrees(&git, &dir.join("main/src/missing")).unwrap();
    assert_eq!(
        entries,
        vec![
            GitWorktreeEntry { path: dir.join("bare.git"), head: None },
            GitWorktreeEntry { path: dir.join("main"), head: Some("1111aaaa".into()) },
            GitWorktreeEntry { path: dir.join("gone"), head: Some("2222bbbb".into()) },
        ]
    );
    let calls = git.calls.borrow();
    assert_eq!(calls[0].0, dir.join("main"), "git runs in the nearest existing folder");
    assert_eq!(calls[0].1, ["worktree", "list", "--porcelain"]);
}

#[test]
fn none_outside_a_repository() {
    let dir = temp_dir("worktree-list-none");
    assert_eq!(list_git_worktrees(&FakeGit::new(|_: &Path, _: &[&str]| not_a_repository()), &dir), None);
}
