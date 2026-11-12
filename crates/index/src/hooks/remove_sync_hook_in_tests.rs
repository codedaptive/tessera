use super::hooks_test_support::{read, repo_vcs};
use super::{install_sync_hook_in, remove_sync_hook_in, GitHookName, DEFAULT_SYNC_HOOKS};
use ::repo_state::git::temp_dir;
use ::repo_state::git::fake_vcs::FakeVcs;

#[test]
fn deletes_a_hook_that_was_only_ours() {
    let root = temp_dir("remove-only-ours");
    let vcs = repo_vcs(root.to_path_buf());
    let hooks = root.join(".git/hooks");
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS);
    let result = remove_sync_hook_in(&vcs, &root, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
    for hook in DEFAULT_SYNC_HOOKS {
        assert!(!hooks.join(hook.as_str()).exists());
    }
}

#[test]
fn keeps_user_content_when_the_hook_is_shared() {
    let root = temp_dir("remove-shared");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/bin/sh\necho mine\n").unwrap();
    let vcs = repo_vcs(root.to_path_buf());
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    remove_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    assert_eq!(read(&hooks.join("post-commit")), "#!/bin/sh\necho mine\n");
}

#[test]
fn remove_takes_out_an_older_block_of_its_own_tree() {
    let root = temp_dir("remove-older-block");
    let vcs = repo_vcs(root.to_path_buf());
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(
        hooks.join("post-commit"),
        "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\necho mine\n",
    ).unwrap();
    let result = remove_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    assert_eq!(result.installed, vec![GitHookName::PostCommit]);
    assert_eq!(read(&hooks.join("post-commit")), "#!/bin/sh\necho mine\n");
}

#[test]
fn removes_only_its_own_roots_block() {
    let top = temp_dir("remove-roots");
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let vcs = repo_vcs(top.to_path_buf());
    let hooks = top.join(".git/hooks");
    install_sync_hook_in(&vcs, &top, Some(hooks.clone()), &[GitHookName::PostCommit]);
    install_sync_hook_in(&vcs, &app, Some(hooks.clone()), &[GitHookName::PostCommit]);
    let file = hooks.join("post-commit");
    assert_eq!(read(&file).matches("# >>> codegraph sync hook >>>").count(), 2);
    let result = remove_sync_hook_in(&vcs, &app, Some(hooks), &[GitHookName::PostCommit]);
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
    let vcs = repo_vcs(root.to_path_buf());
    let result = remove_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostMerge]);
    assert!(result.installed.is_empty());
    assert_eq!(read(&hooks.join("post-merge")), "#!/bin/sh\n\n\necho x   \n\n");
}

#[test]
fn missing_hooks_directory_is_skipped() {
    let root = temp_dir("remove-no-repo");
    let result = remove_sync_hook_in(&FakeVcs::default(), &root, None, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("not a git repository"));
}
