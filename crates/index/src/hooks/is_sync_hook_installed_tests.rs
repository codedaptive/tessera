use super::hooks_test_support::repo_git;
use super::{install_git_sync_hook, is_sync_hook_installed, GitHookName, DEFAULT_SYNC_HOOKS};
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn reports_its_own_install_and_not_another_roots() {
    let top = temp_dir("installed-roots");
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let git = repo_git(top.to_path_buf(), ".git/hooks");
    assert!(!is_sync_hook_installed(&git, &top, &DEFAULT_SYNC_HOOKS));
    install_git_sync_hook(&git, &app, &[GitHookName::PostMerge]);
    // git answers `--git-path hooks` relative to the cwd: the app's hooks folder is its own here.
    assert!(is_sync_hook_installed(&git, &app, &DEFAULT_SYNC_HOOKS));
    assert!(!is_sync_hook_installed(&git, &app, &[GitHookName::PostCommit]));
    let shared = repo_git(top.to_path_buf(), &top.join(".git/hooks").display().to_string());
    install_git_sync_hook(&shared, &app, &[GitHookName::PostCommit]);
    assert!(!is_sync_hook_installed(&shared, &top, &DEFAULT_SYNC_HOOKS));
}

#[test]
fn an_older_block_naming_no_root_belongs_to_the_top_level_project() {
    let top = temp_dir("installed-older");
    let app = top.join("packages/app");
    std::fs::create_dir_all(&app).unwrap();
    let hooks = top.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let older = "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\n";
    std::fs::write(hooks.join("post-commit"), older).unwrap();
    let git = repo_git(top.to_path_buf(), &hooks.display().to_string());
    assert!(is_sync_hook_installed(&git, &top, &DEFAULT_SYNC_HOOKS));
    assert!(!is_sync_hook_installed(&git, &app, &DEFAULT_SYNC_HOOKS));
}
