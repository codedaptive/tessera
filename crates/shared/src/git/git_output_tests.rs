use super::{git_output, GitEnvPolicy};
use crate::test_repo::init_repo;
use crate::test_repo::TempDir;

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

/// Set by `inherited_git_variables_are_removed_in_a_child_process` for the child it spawns: the repository the
/// child asks git about.
const CHILD_REPO: &str = "TESSERA_GIT_OUTPUT_CHILD_REPO";
/// The repository the child's inherited `GIT_DIR` and `GIT_WORK_TREE` point at.
const CHILD_FOREIGN: &str = "TESSERA_GIT_OUTPUT_CHILD_FOREIGN";

/// The child's half: runs only inside the child process the test below spawns (a normal run returns at once),
/// so the inherited `GIT_*` variables never touch this process's environment, which every test shares.
#[test]
fn child_answers_from_its_cwd_despite_inherited_git_variables() {
    let (Ok(repo), Ok(foreign)) = (std::env::var(CHILD_REPO), std::env::var(CHILD_FOREIGN)) else {
        return;
    };
    // The inherited variables do redirect a plain git call: without the removal the answer would be `foreign`.
    let plain = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .current_dir(&repo)
        .output()
        .expect("git runs");
    assert_eq!(String::from_utf8_lossy(&plain.stdout).trim(), foreign);
    for policy in [GitEnvPolicy::Lifecycle, GitEnvPolicy::Hook] {
        let out = git_output(
            std::path::Path::new(&repo),
            &["rev-parse", "--show-toplevel"],
            policy,
        );
        assert_eq!(out.as_deref(), Some(repo.as_str()), "{policy:?}");
    }
}

#[test]
fn inherited_git_variables_are_removed_in_a_child_process() {
    let tmp = TempDir::new("gout-env");
    let repo = init_repo(&tmp.join("repo"));
    let foreign = init_repo(&tmp.join("foreign"));
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "shared::git::git_output_tests::child_answers_from_its_cwd_despite_inherited_git_variables",
            "--test-threads=1",
        ])
        .env(CHILD_REPO, &repo)
        .env(CHILD_FOREIGN, &foreign)
        .env("GIT_DIR", foreign.join(".git"))
        .env("GIT_WORK_TREE", &foreign)
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("1 passed"), "{stdout}");
}
