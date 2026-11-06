use std::path::Path;

use super::{nested_repository_below, NestedRepository};
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

#[test]
fn returns_the_nested_or_assumed_repository_and_nothing_else() {
    let base = temp_dir("nested-below");
    let repo = base.join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let (r, b) = (repo.clone(), base.clone());
    // git answers for the clone and fails on the index root's common dir: the clone is assumed nested.
    let git = FakeGit::new(move |cwd: &Path, args: &[&str]| match args {
        ["rev-parse", "--show-toplevel"] if cwd.starts_with(&r) => GitAnswer::Ok(r.display().to_string()),
        ["rev-parse", "--git-common-dir"] if cwd == b => GitAnswer::Unavailable,
        ["rev-parse", "--git-common-dir"] => GitAnswer::Ok(r.join(".git").display().to_string()),
        _ => GitAnswer::Unavailable,
    });
    let expected = NestedRepository { root: repo.clone(), rel_path: "repo".into() };
    assert_eq!(nested_repository_below(&git, &repo, &base), Some(expected));
    let silent = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable);
    assert_eq!(nested_repository_below(&silent, &repo, &base), None);
}
