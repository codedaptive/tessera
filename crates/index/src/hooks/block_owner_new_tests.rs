use super::block_owner::BlockOwner;
use super::hooks_test_support::repo_git;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn keys_the_resolved_root_and_asks_git_nothing_yet() {
    let root = temp_dir("owner-new");
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    let spelled = root.join("sub/..");
    let owner = BlockOwner::new(&git, &spelled);
    assert_eq!(owner.root, root.display().to_string());
    assert!(owner.toplevel.get().is_none());
    assert!(git.calls.borrow().is_empty());
}
