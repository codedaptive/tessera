use crate::extract::discover::run_git;

#[test]
fn returns_stdout_on_success_and_none_on_failure() {
    let version = run_git(&std::env::temp_dir(), &["--version"]).unwrap();
    assert!(version.starts_with("git version"));
    assert!(run_git(&std::env::temp_dir(), &["no-such-subcommand-tessera"]).is_none());
}
