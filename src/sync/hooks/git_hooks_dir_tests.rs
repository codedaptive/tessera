use super::git_hooks_dir::git_hooks_dir;
use super::hooks_test_support::repo_git;
use crate::sync::git::fake_git::temp_dir;

#[test]
fn resolves_a_relative_answer_and_keeps_an_absolute_one() {
    let root = temp_dir("hooks-dir");
    assert_eq!(git_hooks_dir(&repo_git(root.clone(), ".git/hooks"), &root), Some(root.join(".git/hooks")));
    assert_eq!(git_hooks_dir(&repo_git(root.clone(), "/shared/hooks"), &root), Some("/shared/hooks".into()));
    assert_eq!(git_hooks_dir(&repo_git(root.join("elsewhere"), ".git/hooks"), &root), None);
}
