use std::path::Path;

use super::git_worktree_root;
use crate::git::fake_git::not_a_repository;
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

#[test]
fn reports_the_toplevel_canonical() {
    let dir = temp_dir("toplevel");
    std::fs::create_dir(dir.join("real")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.join("real"), dir.join("link")).unwrap();
    let link = if cfg!(unix) { dir.join("link") } else { dir.join("real") };
    let git = FakeGit::new(move |_: &Path, _: &[&str]| GitAnswer::Ok(link.display().to_string()));
    assert_eq!(git_worktree_root(&git, &dir), Some(dir.join("real")));
    assert_eq!(git.calls.borrow()[0].1, ["rev-parse", "--show-toplevel"]);
}

#[test]
fn none_outside_a_repository_or_when_git_is_missing() {
    let dir = temp_dir("toplevel-none");
    assert_eq!(git_worktree_root(&FakeGit::new(|_: &Path, _: &[&str]| not_a_repository()), &dir), None);
    assert_eq!(git_worktree_root(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable), &dir), None);
    assert_eq!(git_worktree_root(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(String::new())), &dir), None);
}
