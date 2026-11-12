use super::hooks_test_support::repo_git;
use super::{is_sync_hook_installed, GitHookName};
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn legacy_git_wrapper_recognizes_an_old_block() {
    let root = temp_dir("legacy-installed");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n").unwrap();
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    assert!(is_sync_hook_installed(&git, &root, &[GitHookName::PostCommit]));
}
