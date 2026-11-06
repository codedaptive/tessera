use super::{git_worktree_root, GitEnvPolicy};
use crate::test_repo::add_worktree;
use crate::test_repo::init_repo;
use crate::test_repo::TempDir;

#[test]
fn a_subdirectory_resolves_to_the_checkout_root() {
    let tmp = TempDir::new("gwr-sub");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(
        git_worktree_root(&repo.join("src/deep/sub"), GitEnvPolicy::Hook),
        Some(repo)
    );
}

#[test]
fn a_linked_worktree_is_its_own_root() {
    let tmp = TempDir::new("gwr-wt");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    assert_eq!(
        git_worktree_root(&wt.join("src/deep"), GitEnvPolicy::Lifecycle),
        Some(wt)
    );
}

#[test]
fn a_path_reached_through_a_link_gives_the_real_root() {
    let tmp = TempDir::new("gwr-link");
    let repo = init_repo(&tmp.join("repo"));
    std::os::unix::fs::symlink(&repo, tmp.join("link")).unwrap();
    assert_eq!(
        git_worktree_root(&tmp.join("link/src"), GitEnvPolicy::Hook),
        Some(repo)
    );
}

#[test]
fn a_missing_path_is_asked_about_through_its_nearest_existing_ancestor() {
    let tmp = TempDir::new("gwr-missing");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(
        git_worktree_root(&repo.join("not/created"), GitEnvPolicy::Hook),
        Some(repo)
    );
}

#[test]
fn outside_git_is_none() {
    let tmp = TempDir::new("gwr-plain");
    std::fs::create_dir(tmp.join("plain")).unwrap();
    assert_eq!(
        git_worktree_root(&tmp.join("plain"), GitEnvPolicy::Hook),
        None
    );
}
