use super::{git_output, GitEnvPolicy};
use crate::server::test_repo::{init_repo, TempDir};

#[test]
fn returns_trimmed_stdout_of_a_successful_call() {
    let tmp = TempDir::new("gout-ok");
    let repo = init_repo(&tmp.join("repo"));
    let out = git_output(
        &repo,
        &["rev-parse", "--show-toplevel"],
        GitEnvPolicy::Lifecycle,
    );
    assert_eq!(out.as_deref(), Some(repo.to_str().unwrap()));
}

#[test]
fn a_failing_call_is_none() {
    let tmp = TempDir::new("gout-fail");
    assert_eq!(
        git_output(
            &tmp.path,
            &["rev-parse", "--show-toplevel"],
            GitEnvPolicy::Hook
        ),
        None
    );
}

#[test]
fn a_missing_working_directory_is_none() {
    let tmp = TempDir::new("gout-nodir");
    assert_eq!(
        git_output(&tmp.join("absent"), &["--version"], GitEnvPolicy::Lifecycle),
        None
    );
}
