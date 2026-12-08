use shared::git::{git_worktree_root, GitEnvPolicy};
use shared::test_repo::{add_worktree, init_repo, TempDir};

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
