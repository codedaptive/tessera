use std::path::Path;

use super::{CommitDistance, GitCommitDistance};
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

#[test]
fn counts_the_symmetric_difference() {
    let dir = temp_dir("distance");
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok("7".into()));
    let distance = GitCommitDistance { git: &git, dir: dir.clone() };
    assert_eq!(distance.distance("abcd1234", "ef567890"), Some(7));
    assert_eq!(git.calls.borrow()[0].1, ["rev-list", "--count", "abcd1234...ef567890"]);
}

#[test]
fn only_object_ids_reach_git() {
    let dir = temp_dir("distance-ids");
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok("1".into()));
    let distance = GitCommitDistance { git: &git, dir: dir.to_path_buf() };
    for bad in ["--all", "HEAD", "abc", "main~1", &"a".repeat(65)] {
        assert_eq!(distance.distance(bad, "abcd"), None, "{bad}");
    }
    assert!(git.calls.borrow().is_empty());
}

#[test]
fn an_unknown_commit_or_odd_output_has_no_distance() {
    let dir = temp_dir("distance-fail");
    let failed = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Exit { status: Some(128), stderr: "bad revision".into() });
    assert_eq!(GitCommitDistance { git: &failed, dir: dir.clone() }.distance("abcd", "ef01"), None);
    let odd = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok("3 commits".into()));
    assert_eq!(GitCommitDistance { git: &odd, dir: dir.to_path_buf() }.distance("abcd", "ef01"), None);
}
