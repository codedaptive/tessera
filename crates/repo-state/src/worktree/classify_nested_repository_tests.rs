use std::path::Path;

use super::{classify_nested_repository, NestedRepository, NestedVerdict};
use crate::git::fake_git::FakeGit;
use crate::git::temp_dir;
use crate::GitAnswer;

#[test]
fn old_git_entry_point_still_classifies_an_embedded_clone() {
    let base = temp_dir("nested-git-wrapper");
    let repo = base.join("vendor/lib");
    std::fs::create_dir_all(&repo).unwrap();
    let root = repo.clone();
    let index = base.to_path_buf();
    let git = FakeGit::new(move |cwd: &Path, args: &[&str]| match args {
        ["rev-parse", "--show-toplevel"] => GitAnswer::Ok(root.display().to_string()),
        ["rev-parse", "--git-common-dir"] if cwd == index => GitAnswer::Ok(index.join(".git").display().to_string()),
        ["rev-parse", "--git-common-dir"] => GitAnswer::Ok(root.join(".git").display().to_string()),
        _ => GitAnswer::Unavailable,
    });
    assert_eq!(classify_nested_repository(&git, &repo, &base), NestedVerdict::Nested(NestedRepository { root: repo, rel_path: "vendor/lib".into() }));
}
