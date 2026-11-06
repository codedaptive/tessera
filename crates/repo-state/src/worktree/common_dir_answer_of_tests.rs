use std::path::Path;

use super::common_dir_answer::CommonDirAnswer;
use crate::git::fake_git::not_a_repository;
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

#[test]
fn a_relative_answer_is_resolved_against_the_folder() {
    let dir = temp_dir("common-relative");
    std::fs::create_dir(dir.join(".git")).unwrap();
    let git = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(".git".into()));
    assert_eq!(CommonDirAnswer::of(&git, &dir), CommonDirAnswer::Dir(dir.join(".git")));
}

#[test]
fn only_git_saying_so_is_not_a_repository() {
    let dir = temp_dir("common-kinds");
    assert_eq!(CommonDirAnswer::of(&FakeGit::new(|_: &Path, _: &[&str]| not_a_repository()), &dir), CommonDirAnswer::NotARepository);
    let refused = GitAnswer::Exit { status: Some(128), stderr: "fatal: detected dubious ownership".into() };
    assert_eq!(CommonDirAnswer::of(&FakeGit::new(move |_: &Path, _: &[&str]| refused.clone()), &dir), CommonDirAnswer::Failed);
    let other = GitAnswer::Exit { status: Some(1), stderr: "not a git repository".into() };
    assert_eq!(CommonDirAnswer::of(&FakeGit::new(move |_: &Path, _: &[&str]| other.clone()), &dir), CommonDirAnswer::Failed);
    assert_eq!(CommonDirAnswer::of(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable), &dir), CommonDirAnswer::Failed);
    assert_eq!(CommonDirAnswer::of(&FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(String::new())), &dir), CommonDirAnswer::Failed);
}
