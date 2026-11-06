use std::path::{Path, PathBuf};

use super::{classify_nested_repository, NestedRepository, NestedVerdict};
use crate::git::fake_git::not_a_repository;
use crate::git::fake_git::temp_dir;
use crate::git::fake_git::FakeGit;
use crate::GitAnswer;

/// git over `trees` (root, common dir answer), innermost first; `index_common` overrides the answer for a cwd that
/// is exactly `index_root`.
fn fake(trees: Vec<(PathBuf, GitAnswer)>, index: Option<(PathBuf, GitAnswer)>) -> FakeGit<impl Fn(&Path, &[&str]) -> GitAnswer> {
    FakeGit::new(move |cwd: &Path, args: &[&str]| {
        if let (Some((root, answer)), ["rev-parse", "--git-common-dir"]) = (&index, args) {
            if cwd == root {
                return answer.clone();
            }
        }
        let Some((root, common)) = trees.iter().find(|(root, _)| cwd.starts_with(root)) else {
            return not_a_repository();
        };
        match args {
            ["rev-parse", "--show-toplevel"] => GitAnswer::Ok(root.display().to_string()),
            ["rev-parse", "--git-common-dir"] => common.clone(),
            _ => GitAnswer::Unavailable,
        }
    })
}

fn dir_answer(p: &Path) -> GitAnswer {
    std::fs::create_dir_all(p).unwrap();
    GitAnswer::Ok(p.display().to_string())
}

#[test]
fn an_embedded_clone_below_the_index_root_is_nested_with_its_prefix() {
    let base = temp_dir("nested-clone");
    let clone = base.join("vendor/lib");
    std::fs::create_dir_all(clone.join("src")).unwrap();
    let git = fake(vec![(clone.clone(), dir_answer(&clone.join(".git"))), (base.clone(), dir_answer(&base.join(".git")))], None);
    let expected = NestedVerdict::Nested(NestedRepository { root: clone.clone(), rel_path: "vendor/lib".into() });
    assert_eq!(classify_nested_repository(&git, &clone.join("src/missing.rs"), &base), expected);
}

#[test]
fn the_index_roots_own_tree_and_its_linked_worktrees_are_not_nested() {
    let base = temp_dir("nested-own");
    let wt = base.join(".claude/worktrees/x");
    std::fs::create_dir_all(&wt).unwrap();
    let common = dir_answer(&base.join(".git"));
    let git = fake(vec![(wt.clone(), common.clone()), (base.clone(), common)], None);
    assert_eq!(classify_nested_repository(&git, &base.join("src"), &base), NestedVerdict::NotNested);
    assert_eq!(classify_nested_repository(&git, &wt, &base), NestedVerdict::NotNested);
    // A repository at or above the index root (a sub-project with its own index) is not nested either.
    assert_eq!(classify_nested_repository(&git, &base, &base.join("packages/app")), NestedVerdict::NotNested);
}

#[test]
fn an_index_root_outside_any_repository_counts_as_nested() {
    let base = temp_dir("nested-plain-index");
    let repo = base.join("repo");
    let git = fake(vec![(repo.clone(), dir_answer(&repo.join(".git")))], None);
    let expected = NestedVerdict::Nested(NestedRepository { root: repo.clone(), rel_path: "repo".into() });
    assert_eq!(classify_nested_repository(&git, &repo, &base), expected);
}

#[test]
fn git_failing_is_unknown_and_keeps_the_assumed_repository_only_on_the_index_side() {
    let base = temp_dir("nested-unknown");
    let repo = base.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let silent = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Unavailable);
    assert_eq!(classify_nested_repository(&silent, &repo, &base), NestedVerdict::Unknown { assumed_nested: None });
    let git = fake(vec![(repo.clone(), dir_answer(&repo.join(".git")))], Some((base.clone(), GitAnswer::Unavailable)));
    let assumed = NestedRepository { root: repo.clone(), rel_path: "repo".into() };
    assert_eq!(classify_nested_repository(&git, &repo, &base), NestedVerdict::Unknown { assumed_nested: Some(assumed) });
}
