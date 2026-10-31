use super::fake_git::temp_dir;
use super::{Git, GitAnswer, SystemGit};

#[test]
fn a_successful_call_returns_trimmed_stdout() {
    let answer = SystemGit.run(&std::env::temp_dir(), &["--version"]);
    let GitAnswer::Ok(out) = answer else { panic!("git --version: {answer:?}") };
    assert!(out.starts_with("git version"), "{out}");
    assert!(!out.ends_with('\n'));
}

#[test]
fn outside_a_repository_git_exits_128_in_english() {
    let dir = temp_dir("system-git");
    let answer = SystemGit.run(&dir, &["rev-parse", "--git-common-dir"]);
    match answer {
        GitAnswer::Exit { status, stderr } => {
            assert_eq!(status, Some(128));
            assert!(stderr.to_lowercase().contains("not a git repository"), "{stderr}");
        }
        other => panic!("expected exit 128, got {other:?}"),
    }
}

#[test]
fn a_missing_working_directory_is_unavailable() {
    let dir = temp_dir("system-git-missing");
    assert_eq!(SystemGit.run(&dir.join("gone"), &["--version"]), GitAnswer::Unavailable);
}
