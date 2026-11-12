use std::path::{Path, PathBuf};

use super::fake_git::FakeGit;
use super::{GitAnswer, GitAsVcs, Revision, Vcs, VcsError};

fn rev_parse(option: &str) -> Vec<(PathBuf, Vec<String>)> {
    vec![(PathBuf::from("/example/checkout"), vec!["rev-parse".into(), option.into()])]
}

#[test]
fn shared_store_joins_a_relative_answer_onto_the_folder_and_keeps_an_absolute_one() {
    let dir = Path::new("/example/checkout");
    for (text, expected) in [(".git", "/example/checkout/.git"), ("/main/checkout/.git", "/main/checkout/.git")] {
        let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(text.into()));
        assert_eq!(GitAsVcs(&git).shared_store(dir), Ok(PathBuf::from(expected)));
        assert_eq!(*git.calls.borrow(), rev_parse("--git-common-dir"));
    }
}

#[test]
fn working_copy_root_is_the_answer_as_printed() {
    let dir = Path::new("/example/checkout");
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok("/example/checkout".into()));
    assert_eq!(GitAsVcs(&git).working_copy_root(dir), Ok(PathBuf::from("/example/checkout")));
    assert_eq!(*git.calls.borrow(), rev_parse("--show-toplevel"));
}

#[test]
fn root_and_shared_store_pass_git_failures_through_unjoined() {
    let dir = Path::new("/example/checkout");
    let cases = [
        (GitAnswer::Exit { status: Some(128), stderr: "fatal: NOT A GIT REPOSITORY\n".into() }, VcsError::NotAWorkingCopy),
        (GitAnswer::Exit { status: Some(128), stderr: "  permission denied\n".into() }, VcsError::Failed("permission denied".into())),
        (GitAnswer::Unavailable, VcsError::Unavailable),
    ];
    for (answer, expected) in cases {
        for (root, option) in [(true, "--show-toplevel"), (false, "--git-common-dir")] {
            let git = FakeGit::new(|_: &Path, _: &[&str]| answer.clone());
            let bridge = GitAsVcs(&git);
            let actual = if root { bridge.working_copy_root(dir) } else { bridge.shared_store(dir) };
            assert_eq!(actual, Err(expected.clone()));
            assert_eq!(*git.calls.borrow(), rev_parse(option));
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
