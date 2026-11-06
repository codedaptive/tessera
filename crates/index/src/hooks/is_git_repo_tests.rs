use std::path::Path;

use super::hooks_test_support::repo_git;
use super::is_git_repo;
use ::repo_state::git::fake_git::temp_dir;
use ::repo_state::git::fake_git::FakeGit;
use ::repo_state::GitAnswer;

#[test]
fn true_only_when_git_says_true() {
    let root = temp_dir("is-git-repo");
    assert!(is_git_repo(&repo_git(root.to_path_buf(), ".git/hooks"), &root));
    assert!(!is_git_repo(&repo_git(root.join("x"), ".git/hooks"), &root));
    assert!(!is_git_repo(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok("false".into())), &root));
    assert!(!is_git_repo(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable), &root));
}
