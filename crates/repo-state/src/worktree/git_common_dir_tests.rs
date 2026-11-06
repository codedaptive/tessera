use std::path::Path;

use super::git_common_dir;
use crate::git::fake_git::not_a_repository;
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

#[test]
fn the_shared_git_folder_or_none() {
    let dir = temp_dir("git-common-dir");
    std::fs::create_dir(dir.join(".git")).unwrap();
    let common = dir.join(".git");
    let answer = common.display().to_string();
    let git = FakeGit::new(move |_: &Path, _: &[&str]| GitAnswer::Ok(answer.clone()));
    assert_eq!(git_common_dir(&git, &dir), Some(common));
    assert_eq!(git.calls.borrow()[0].1, ["rev-parse", "--git-common-dir"]);
    assert_eq!(git_common_dir(&FakeGit::new(|_: &Path, _: &[&str]| not_a_repository()), &dir), None);
    assert_eq!(git_common_dir(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable), &dir), None);
}
