use super::hooks_test_support::{read, repo_git};
use super::{install_git_sync_hook, remove_git_sync_hook, GitHookName, DEFAULT_SYNC_HOOKS};
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn deletes_a_hook_that_was_only_ours() {
    let root = temp_dir("remove-only-ours");
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    install_git_sync_hook(&git, &root, &DEFAULT_SYNC_HOOKS);
    let result = remove_git_sync_hook(&git, &root, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
    for hook in DEFAULT_SYNC_HOOKS {
        assert!(!root.join(".git/hooks").join(hook.as_str()).exists());
    }
}

#[test]
fn keeps_user_content_when_the_hook_is_shared() {
    let root = temp_dir("remove-shared");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/bin/sh\necho mine\n").unwrap();
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    install_git_sync_hook(&git, &root, &[GitHookName::PostCommit]);
    remove_git_sync_hook(&git, &root, &[GitHookName::PostCommit]);
    assert_eq!(read(&hooks.join("post-commit")), "#!/bin/sh\necho mine\n");
}

#[test]
fn removes_only_its_own_roots_block() {
    let top = temp_dir("remove-roots");
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let git = repo_git(top.to_path_buf(), &top.join(".git/hooks").display().to_string());
    install_git_sync_hook(&git, &top, &[GitHookName::PostCommit]);
    install_git_sync_hook(&git, &app, &[GitHookName::PostCommit]);
    let file = top.join(".git/hooks/post-commit");
    assert_eq!(read(&file).matches("# >>> codegraph sync hook >>>").count(), 2);
    let result = remove_git_sync_hook(&git, &app, &[GitHookName::PostCommit]);
    assert_eq!(result.installed, vec![GitHookName::PostCommit]);
    let text = read(&file);
    assert_eq!(text.matches("# >>> codegraph sync hook >>>").count(), 1);
    assert!(text.contains(&format!("# codegraph-root: {}\n", top.display())));
    assert!(!text.contains(&format!("# codegraph-root: {}\n", app.display())));
}

#[test]
fn a_hook_without_our_block_is_not_touched() {
    let root = temp_dir("remove-none");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-merge"), "#!/bin/sh\n\n\necho x   \n\n").unwrap();
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    let result = remove_git_sync_hook(&git, &root, &[GitHookName::PostMerge]);
    assert!(result.installed.is_empty());
    assert_eq!(read(&hooks.join("post-merge")), "#!/bin/sh\n\n\necho x   \n\n");
}
