use std::path::{Path, PathBuf};

use super::fake_git::FakeGit;
use super::{GitAnswer, GitAsVcs, VcsError};

#[test]
fn hooks_dir_resolves_relative_and_preserves_absolute_paths() {
    let dir = Path::new("/example/checkout");
    for (text, expected) in [(".git/hooks", "/example/checkout/.git/hooks"), ("/shared/hooks", "/shared/hooks")] {
        let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(text.into()));
        assert_eq!(GitAsVcs(&git).hooks_dir(dir), Ok(PathBuf::from(expected)));
        assert_eq!(*git.calls.borrow(), vec![(dir.to_path_buf(), vec!["rev-parse".into(), "--git-path".into(), "hooks".into()])]);
    }
}

#[test]
fn hooks_dir_translates_git_failures() {
    let dir = Path::new("/example/checkout");
    let cases = [
        (GitAnswer::Exit { status: Some(128), stderr: "NOT A GIT REPOSITORY\n".into() }, VcsError::NotAWorkingCopy),
        (GitAnswer::Exit { status: Some(1), stderr: " not a git repository \n".into() }, VcsError::Failed("not a git repository".into())),
        (GitAnswer::Exit { status: Some(128), stderr: " denied \n".into() }, VcsError::Failed("denied".into())),
        (GitAnswer::Exit { status: None, stderr: " interrupted \n".into() }, VcsError::Failed("interrupted".into())),
        (GitAnswer::Unavailable, VcsError::Unavailable),
    ];
    for (answer, expected) in cases {
        let git = FakeGit::new(|_: &Path, _: &[&str]| answer.clone());
        assert_eq!(GitAsVcs(&git).hooks_dir(dir), Err(expected));
        assert_eq!(*git.calls.borrow(), vec![(dir.to_path_buf(), vec!["rev-parse".into(), "--git-path".into(), "hooks".into()])]);
    }
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(String::new()));
    assert!(matches!(GitAsVcs(&git).hooks_dir(dir), Err(VcsError::Failed(_))));
    assert_eq!(*git.calls.borrow(), vec![(dir.to_path_buf(), vec!["rev-parse".into(), "--git-path".into(), "hooks".into()])]);
}
