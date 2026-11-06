use std::path::Path;

use super::hooks_test_support::{read, repo_git};
use super::{install_git_sync_hook, GitHookName, DEFAULT_SYNC_HOOKS};
use ::shared::PROGRAM_NAME;
use ::repo_state::git::fake_git::temp_dir;
use ::repo_state::git::fake_git::FakeGit;
use ::repo_state::GitAnswer;

#[test]
fn installs_all_default_hooks_executable_invoking_the_program_sync() {
    let root = temp_dir("install-defaults");
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    let result = install_git_sync_hook(&git, &root, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
    assert_eq!(result.hooks_dir, Some(root.join(".git/hooks")));
    assert_eq!(result.skipped, None);
    for hook in DEFAULT_SYNC_HOOKS {
        let file = root.join(".git/hooks").join(hook.as_str());
        let text = read(&file);
        assert!(text.starts_with("#!/bin/sh\n# >>> codegraph sync hook >>>\n"), "{text}");
        assert!(text.contains(&format!("( {PROGRAM_NAME} sync '{}' >/dev/null 2>&1 & )", root.display())));
        assert!(text.contains(&format!("command -v {PROGRAM_NAME}")));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o755);
        }
    }
}

#[test]
fn reinstalling_does_not_duplicate_the_block() {
    let root = temp_dir("install-idempotent");
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    install_git_sync_hook(&git, &root, &[GitHookName::PostCommit]);
    let first = read(&root.join(".git/hooks/post-commit"));
    install_git_sync_hook(&git, &root, &[GitHookName::PostCommit]);
    let second = read(&root.join(".git/hooks/post-commit"));
    assert_eq!(first, second);
    assert_eq!(second.matches("# >>> codegraph sync hook >>>").count(), 1);
}

#[test]
fn keeps_a_user_hook_and_goes_right_after_its_shebang() {
    let root = temp_dir("install-user");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-merge"), "#!/bin/bash\n\necho user-hook\nexit 0\n").unwrap();
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    install_git_sync_hook(&git, &root, &[GitHookName::PostMerge]);
    let text = read(&hooks.join("post-merge"));
    assert!(text.starts_with("#!/bin/bash\n# >>> codegraph sync hook >>>\n"), "{text}");
    assert!(text.ends_with("# <<< codegraph sync hook <<<\n\necho user-hook\nexit 0\n"), "{text}");
}

#[test]
fn leaves_a_hook_in_another_language_untouched() {
    let root = temp_dir("install-python");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/usr/bin/env python3\nprint('hi')\n").unwrap();
    let git = repo_git(root.to_path_buf(), ".git/hooks");
    let result = install_git_sync_hook(&git, &root, &[GitHookName::PostCommit, GitHookName::PostMerge]);
    assert_eq!(result.unsupported, vec![GitHookName::PostCommit]);
    assert_eq!(result.installed, vec![GitHookName::PostMerge]);
    assert_eq!(read(&hooks.join("post-commit")), "#!/usr/bin/env python3\nprint('hi')\n");
}

#[test]
fn honours_an_absolute_hooks_path() {
    let root = temp_dir("install-hooks-path");
    let custom = root.join("custom-hooks");
    let git = repo_git(root.to_path_buf(), &custom.display().to_string());
    let result = install_git_sync_hook(&git, &root, &[GitHookName::PostCheckout]);
    assert_eq!(result.hooks_dir, Some(custom.clone()));
    assert!(custom.join("post-checkout").exists());
}

#[test]
fn skips_outside_a_repository_and_for_a_path_with_a_line_break() {
    let root = temp_dir("install-skip");
    let git = FakeGit::new(|_: &Path, _: &[&str]| ::repo_state::git::fake_git::not_a_repository());
    let result = install_git_sync_hook(&git, &root, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("not a git repository"));
    assert_eq!(result.hooks_dir, None);
    let odd = root.join("a\nb");
    let any = FakeGit::new(|_: &Path, _: &[&str]| GitAnswer::Ok(".git/hooks".into()));
    let result = install_git_sync_hook(&any, &odd, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("the project path contains a line break"));
    assert!(any.calls.borrow().is_empty(), "nothing is asked of git for such a path");
}
