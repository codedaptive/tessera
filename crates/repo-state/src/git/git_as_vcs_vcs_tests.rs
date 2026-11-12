use std::path::{Path, PathBuf};

use super::fake_git::FakeGit;
use super::{GitAnswer, GitAsVcs, Revision, Vcs, VcsError};

#[test]
fn root_and_shared_store_translate_answers_and_issue_the_exact_question() {
    let dir = Path::new("/example/checkout");
    let cases = [
        (GitAnswer::Ok("relative/path".into()), Ok(PathBuf::from("relative/path"))),
        (GitAnswer::Ok(String::new()), Err(VcsError::Failed(String::new()))),
        (GitAnswer::Exit { status: Some(128), stderr: "fatal: NOT A GIT REPOSITORY\n".into() }, Err(VcsError::NotAWorkingCopy)),
        (GitAnswer::Exit { status: Some(1), stderr: " not a git repository \n".into() }, Err(VcsError::Failed("not a git repository".into()))),
        (GitAnswer::Exit { status: Some(128), stderr: "  permission denied\n".into() }, Err(VcsError::Failed("permission denied".into()))),
        (GitAnswer::Exit { status: None, stderr: " stopped \n".into() }, Err(VcsError::Failed("stopped".into()))),
        (GitAnswer::Unavailable, Err(VcsError::Unavailable)),
    ];
    for (answer, expected) in cases {
        for (root, option) in [(true, "--show-toplevel"), (false, "--git-common-dir")] {
            let git = FakeGit::new(|_: &Path, _: &[&str]| answer.clone());
            let bridge = GitAsVcs(&git);
            let actual = if root { bridge.working_copy_root(dir) } else { bridge.shared_store(dir) };
            if matches!(&answer, GitAnswer::Ok(text) if text.is_empty()) {
                assert!(matches!(actual, Err(VcsError::Failed(_))));
            } else {
                assert_eq!(actual, expected);
            }
            assert_eq!(*git.calls.borrow(), vec![(dir.to_path_buf(), vec!["rev-parse".into(), option.into()])]);
        }
    }
}

#[test]
fn unsupported_questions_return_unavailable_without_invoking_git() {
    let dir = Path::new("/example/checkout");
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok("unexpected".into()));
    let bridge = GitAsVcs(&git);
    let a = Revision("a".into());
    let b = Revision("b".into());
    assert_eq!(bridge.revision(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.changed_between(dir, &a, &b), Err(VcsError::Unavailable));
    assert_eq!(bridge.dirty_paths(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.files(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.is_ignored(dir, Path::new("x")), Err(VcsError::Unavailable));
    assert_eq!(bridge.ignored_folders(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.ignore_rule_files(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.nested_repositories(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.untracked_folders(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.sibling_working_copies(dir), Err(VcsError::Unavailable));
    assert_eq!(bridge.revision_distance(dir, &a, &b), Err(VcsError::Unavailable));
    assert!(git.calls.borrow().is_empty());
}
