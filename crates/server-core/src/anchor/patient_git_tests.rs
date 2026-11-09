use super::patient_git::PatientGit;
use ::repo_state::{Git, GitAnswer};
use ::shared::test_repo::{init_repo, TempDir};

#[test]
fn patient_git_answers_with_real_git_version() {
    let tmp = TempDir::new("patient-git-version");
    let answer = PatientGit.run(&tmp.path, &["--version"]);
    assert!(matches!(answer, GitAnswer::Ok(ref version) if version.starts_with("git version")), "{answer:?}");
}

#[test]
fn patient_git_answers_with_repository_top_level() {
    let tmp = TempDir::new("patient-git-top-level");
    let root = init_repo(&tmp.join("repo"));
    assert_eq!(
        PatientGit.run(&root, &["rev-parse", "--show-toplevel"]),
        GitAnswer::Ok(root.display().to_string())
    );
}
