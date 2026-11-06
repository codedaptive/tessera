use super::block_owner::BlockOwner;
use super::hooks_test_support::repo_git;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn owns_its_root_and_an_older_block_only_at_the_top_level() {
    let top = temp_dir("owner");
    let app = top.join("app");
    std::fs::create_dir_all(&app).unwrap();
    let git = repo_git(top.to_path_buf(), ".git/hooks");
    let top_owner = BlockOwner::new(&git, &top);
    assert!(top_owner.owns(Some(&top.display().to_string())));
    assert!(!top_owner.owns(Some(&app.display().to_string())));
    assert!(top_owner.owns(None));
    assert!(top_owner.owns(None));
    assert_eq!(git.calls.borrow().len(), 1, "the toplevel is asked once");
    assert!(!BlockOwner::new(&git, &app).owns(None));
}
