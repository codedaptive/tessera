use std::path::{Path, PathBuf};

use super::fake_git::FakeGit;
use super::{GitAnswer, GitAsVcs, VcsError};

fn ask(answer: GitAnswer) -> Result<PathBuf, VcsError> {
    let git = FakeGit::new(move |_: &Path, _: &[&str]| answer.clone());
    let actual = GitAsVcs(&git).ask(Path::new("/example/checkout"), &["rev-parse", "--absolute-git-dir"]);
    assert_eq!(*git.calls.borrow(), vec![(PathBuf::from("/example/checkout"), vec!["rev-parse".into(), "--absolute-git-dir".into()])]);
    actual
}

#[test]
fn a_non_empty_answer_is_the_path_as_printed() {
    assert_eq!(ask(GitAnswer::Ok("relative/path".into())), Ok(PathBuf::from("relative/path")));
}

#[test]
fn an_empty_answer_is_failed() {
    assert!(matches!(ask(GitAnswer::Ok(String::new())), Err(VcsError::Failed(_))));
}

#[test]
fn exit_128_not_a_git_repository_in_any_case_is_not_a_working_copy() {
    for stderr in ["fatal: not a git repository (or any of the parent directories): .git\n", "FATAL: NOT A GIT REPOSITORY\n", "Not A Git Repository"] {
        assert_eq!(ask(GitAnswer::Exit { status: Some(128), stderr: stderr.into() }), Err(VcsError::NotAWorkingCopy));
    }
}

#[test]
fn any_other_exit_is_failed_with_trimmed_stderr() {
    let cases = [
        (Some(1), " not a git repository \n", "not a git repository"),
        (Some(128), "  permission denied\n", "permission denied"),
        (None, " stopped \n", "stopped"),
    ];
    for (status, stderr, trimmed) in cases {
        assert_eq!(ask(GitAnswer::Exit { status, stderr: stderr.into() }), Err(VcsError::Failed(trimmed.into())));
    }
}

#[test]
fn a_git_that_could_not_be_asked_is_unavailable() {
    assert_eq!(ask(GitAnswer::Unavailable), Err(VcsError::Unavailable));
}
