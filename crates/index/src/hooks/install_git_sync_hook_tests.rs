use super::hooks_test_support::{read, repo_git};
use super::{install_git_sync_hook, GitHookName};
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn legacy_git_wrapper_installs_over_an_old_block() {
    let root = temp_dir("legacy-install");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n").unwrap();
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    let result = install_git_sync_hook(&git, &root, &[GitHookName::PostCommit]);
    assert_eq!(result.installed, vec![GitHookName::PostCommit]);
    assert_eq!(result.hooks_dir, Some(hooks.clone()));
    assert_eq!(read(&hooks.join("post-commit")).matches("# >>> codegraph sync hook >>>").count(), 1);
}
